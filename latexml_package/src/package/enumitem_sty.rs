use latexml_core::{
  common::arena::SymHashMap,
  definition::{PropertiesClosure, argument::ArgWrap},
  document::Document,
  gullet::unread,
};

use crate::prelude::*;

mod author_keys;
mod before_code;
mod item_joins;

/// Perl: beginEnumItemize($type, $counter, $keys) — enumitem.sty.ltxml L80-112. `enit_type`: the list's
/// kind, enumitem's `\enit@type` (enumitem.sty:130, :944 `\let\enit@type#1`): 0 an enumerate (or an
/// enumerate-type `\newlist`), the only kind whose label and ref enumitem reads for `*` counters
/// (`\enit@enumerate@i`, enumitem.sty:1396-1397), 1 an itemize, 2 a description; an itemize or
/// description label is used as written (:1425-1436, :1459ff). The list sets `\enit@type` for its body,
/// which documents test (`\ifnum\enit@type=\tw@` in an `\inlineitem` built on enumitem's internals;
/// run 340: 28 first errors, witnesses 2004.08004, 2411.02902, 2303.05561).
fn begin_enum_itemize(
  itype: &str,
  counter: &str,
  enit_type: i64,
  inline: bool,
  keys: Option<&KeyVals>,
) -> Result<SymHashMap<Stored>> {
  let enumerate_type = enit_type == 0;
  let kind = match enit_type {
    0 => "\\z@",
    1 => "\\@ne",
    _ => "\\tw@",
  };
  let_i(&T_CS!("\\enit@type"), &T_CS!(kind), None);
  let counter_str = if counter.is_empty() { "@item" } else { counter };
  let level = lookup_int(&s!("{counter_str}level")) + 1;
  let postfix = roman_aux(level);

  let usecounter = if postfix.is_empty() {
    counter_str.to_string()
  } else {
    s!("{counter_str}{postfix}")
  };

  // Merge defaults with argument keyvals. `list<depth>` is the depth of this list, whose
  // `begin_itemize` advances `\@listdepth` below (enumitem's inline lists advance it too,
  // enumitem.sty:1188-1191).
  let listdepth = match lookup_register_quiet("\\@listdepth") {
    Some(RegisterValue::Number(n)) => n.0 + 1,
    _ => 1,
  };
  // enumitem keys a level's `\setlist` by the list's own depth register (`\enit@itemize@i` reads
  // `\@itemdepth`, which only itemizes advance); the `@item` level also counts kernel `\list`s and
  // `\trivlist`s, so an itemize inside a `\list` would take the second level's keys. Repro:
  // list-structure/itemize_label_follows_the_itemize_depth.
  let key_level = if matches!(itype, "itemize" | "inline@itemize") {
    match lookup_register_quiet("\\@itemdepth") {
      Some(RegisterValue::Number(n)) => n.0 + 1,
      _ => 1,
    }
  } else {
    level
  };
  let hash = merged_enumitem_keyvals(itype, enit_type, key_level, listdepth, keys)?;

  // Build BeginItemizeOptions from the merged hash
  let mut opts = BeginItemizeOptions::default();
  if let Some(aw) = hash.get("start") {
    match aw {
      ArgWrap::Number(n) => {
        opts.start = Some(*n);
      },
      ArgWrap::Tokens(toks) => {
        // start may arrive as a token string "12", parse it
        let s = toks.to_string().trim().to_string();
        if let Ok(n) = s.parse::<i64>() {
          opts.start = Some(Number(n));
        }
      },
      _ => {},
    }
  }
  if let Some(series_toks) = hash.get("series").and_then(argwrap_to_tokens) {
    opts.series = Some(series_toks);
  }
  if let Some(resume_toks) = hash.get("resume").and_then(argwrap_to_tokens) {
    opts.resume = Some(resume_toks.to_string());
  }
  if let Some(resume_star_toks) = hash.get("resume*").and_then(argwrap_to_tokens) {
    opts.resume_star = Some(resume_star_toks.to_string());
  }

  // A list's `\descriptionlabel` is the document's: an enclosing keyed description's format (below) stops here.
  if lookup_definition(&T_CS!("\\lx@enit@descriptionlabel"))?.is_some() {
    let_i(
      &T_CS!("\\descriptionlabel"),
      &T_CS!("\\lx@enit@descriptionlabel"),
      None,
    );
  }
  // The list's own margins, its `\list` setup after `\@list<depth>` (enumitem.sty:1383-1400 `\enit@preset`); a
  // description-type list's label, `\newlist{…}{description}` too (:1470).
  let label_format = hash
    .get("font")
    .or_else(|| hash.get("format"))
    .and_then(argwrap_to_tokens);
  let mut setup = Vec::new();
  if enit_type == 2 {
    setup.extend(TokenizeInternal!(r"\let\makelabel\descriptionlabel").unlist());
  }
  for (register, value) in [
    ("\\leftmargin", stated_leftmargin(&hash)),
    ("\\rightmargin", stated_margin(&hash, "rightmargin")),
  ] {
    if let Some(Margin::Stated(value)) = value {
      setup.extend([T_CS!("\\setlength"), T_CS!(register), T_BEGIN!()]);
      setup.extend(value.unlist());
      setup.push(T_END!());
    }
  }
  if !setup.is_empty() {
    opts.setup = Some(Tokens::new(setup));
  }
  let mut props = begin_itemize(itype, Some(counter_str), opts)?;
  if !enumerate_type {
    list_numbers_no_items();
  }
  // label / label* — Perl L94-101. Defined AFTER `begin_itemize`, which aliases an itemize's
  // `\label<usecounter>` to `\labelitem<depth>`: the list's own label wins, as enumitem's
  // `\@itemlabel` does over `\labelitem<depth>` (enumitem.sty:519-521). Repro:
  // list-structure/itemize_label_follows_the_itemize_depth.
  let label_toks = hash
    .get("label")
    .or_else(|| hash.get("label*"))
    .and_then(argwrap_to_tokens);
  if let Some(ref label) = label_toks {
    let llabel = if enumerate_type {
      normalize_label(label, &usecounter)?
    } else {
      label.clone()
    };
    let llabel = if hash.contains_key("label*") && level > 1 {
      let prev_postfix = roman_aux(level - 1);
      let prev_label_cs = T_CS!(s!("\\label{counter_str}{prev_postfix}"));
      let mut combined = vec![prev_label_cs];
      combined.extend(llabel.unlist());
      Tokens::new(combined)
    } else {
      llabel
    };
    def_macro(T_CS!(s!("\\the{usecounter}")), None, llabel.clone(), None)?;
    let label_cs = T_CS!(s!("\\label{usecounter}"));
    def_macro(label_cs, None, llabel, None)?;
    if enit_type != 2 {
      def_macro(T_CS!("\\@itemlabel"), None, Tokens!(label_cs), None)?; // enumitem.sty:520, in a `\newlist` too
    }
    def_macro(
      T_CS!(s!("\\fnum@{usecounter}")),
      None,
      Tokens::new(vec![
        T_BEGIN!(),
        T_CS!("\\makelabel"),
        T_BEGIN!(),
        T_CS!(s!("\\label{usecounter}")),
        T_END!(),
        T_END!(),
      ]),
      None,
    )?;
  }

  // An enumerate's own label or ref is its whole reference: below the first level enumitem empties the counter's
  // `\p@<counter>` (enumitem.sty:551-556 `\enit@reflabel`, "Don't accumulate labels"), so the kernel's `\p@enumii`
  // = `\theenumi` no longer prefixes the parent's label ("(a)(a).i" for `ref=\theenumi.\roman*`). Repro
  // list-structure/enumitem_ref_clears_the_parent_prefix.
  if enumerate_type && level > 1 && (label_toks.is_some() || hash.contains_key("ref")) {
    def_macro(T_CS!(s!("\\p@{usecounter}")), None, Tokens!(), None)?;
  }

  // ref — Perl L102-109
  if let Some(ref_toks) = hash.get("ref").and_then(argwrap_to_tokens) {
    let rref = if enumerate_type {
      normalize_label(&ref_toks, &usecounter)?
    } else {
      ref_toks
    };
    // Perl L104-108 hotfix: if the ref body contains \the<usecounter>,
    // expand it BEFORE redefining \the<usecounter> to itself — otherwise
    // the redefinition is recursive (driver: 1904.10839 with
    // ref=\theenumi{}).
    let the_cs = s!("\\the{usecounter}");
    let rref = if rref.to_string().contains(&the_cs) {
      do_expand(rref)?
    } else {
      rref
    };
    def_macro(T_CS!(the_cs), None, rref, None)?;
  }

  // font / format: `\enit@format` applied inside `\makelabel` (enumitem.sty:448-451, :1394, :1433), a description's
  // after `\descriptionlabel`'s fonts (:1474-1480), which the kernel's `\item[…]` in a `{description}` calls itself
  // (sect06.rs). Perl's `\fnum@font@<ctr>` (enumitem.sty.ltxml:110-111) wraps the label from outside, where a
  // description's `\normalfont` undoes it and a bare `\item` in a `\newlist` description printed its number
  // (1809.03101, 2212.04966, 1810.05092, 2609.31516, 1305.3417). OXIDIZED_DESIGN_DIVERGENCES #1235.
  let_i(&T_CS!("\\enit@format"), &T_CS!("\\@firstofone"), None);
  if let Some(font_toks) = label_format {
    def_macro(T_CS!("\\enit@format"), None, font_toks, None)?;
    let make = if enit_type != 2 {
      r"\def\makelabel#1{\enit@format{#1}}"
    } else if counter_str.starts_with("@desc") {
      // The kernel's `{description}` item calls `\descriptionlabel` (`ref_step_item_counter`), so it reaches the
      // list's `\makelabel` while that is the list's own; a list inside that rebinds `\makelabel` gets the document's.
      r"\let\lx@enit@descriptionlabel\descriptionlabel\let\lx@enit@svlabel\descriptionlabel\def\makelabel#1{\lx@enit@svlabel{\enit@format{#1}}}\let\lx@enit@makelabel\makelabel\def\descriptionlabel#1{\ifx\makelabel\lx@enit@makelabel\expandafter\lx@enit@makelabel\else\expandafter\lx@enit@descriptionlabel\fi{#1}}"
    } else {
      r"\let\lx@enit@svlabel\descriptionlabel\def\makelabel#1{\lx@enit@svlabel{\enit@format{#1}}}"
    };
    digest(TokenizeInternal!(make))?;
  }
  // A description's bare `\item` labels with `\makelabel{}` (its `\@itemlabel` is empty, :1470) and steps no number.
  if enit_type == 2 && label_toks.is_none() && !hash.contains_key("ref") {
    let label = TokenizeInternal!(r"{\lx@item@labelbox{\makelabel{}}}");
    def_macro(T_CS!(s!("\\fnum@{usecounter}")), None, label, None)?;
    def_macro(T_CS!(s!("\\the{usecounter}")), None, Tokens!(), None)?;
  }

  // Surpass-Perl (OXIDIZED_DESIGN #105, issue #559): expose enumitem `leftmargin`
  // for CSS theming. Perl deliberately ignores every positioning key
  // (enumitem.sty.ltxml:54 "# IGNORED: Alignment, Positioning, penalties") to
  // keep the HTML structural; we instead surface `leftmargin` so a theme can act
  // on it. The flush mode `leftmargin=*` (a boolean-like toggle) becomes a
  // semantic `class` the stylesheet themes; an explicit `leftmargin=<dim>`
  // becomes a numeric `--ltx-enum-leftmargin` CSS custom property that the base
  // `.ltx_itemize, .ltx_enumerate { margin-left: var(--ltx-enum-leftmargin, 1em) }`
  // rule consumes (both live in ltx-article/book/report.css).
  let mut classes = Vec::new();
  match stated_leftmargin(&hash) {
    Some(Margin::Computed(flush)) if flush == "*" => classes.push("ltx_leftmargin_flush"),
    Some(Margin::Stated(lm)) => {
      if let Some(css) = css_length(&lm.to_string()) {
        props.insert("cssstyle", s!("--ltx-enum-leftmargin:{css}").into());
      }
    },
    // A non-CSS-length value (a macro/`\dimexpr` like `\parindent`) is dropped rather than leaked into CSS — the
    // list falls back to the default `--ltx-enum-leftmargin` (1em).
    _ => {},
  }
  // A description's label layout, kept as a class the stylesheet lays out (issue 1210, OXIDIZED_DESIGN_DIVERGENCES
  // #1264): a `parleft` alignment (`style=multiline`'s, `merge_key`) wraps the label inside the margin; else the last
  // `style`, `nextline`, puts a label wider than the margin on its own line (enumitem.sty:456-511, :1541-1544).
  if enit_type == 2 && !itype.starts_with("inline@") {
    if key_value(&hash, "align").as_deref() == Some("parleft") {
      classes.push("ltx_description_multiline");
    } else if key_value(&hash, "style").as_deref() == Some("nextline") {
      classes.push("ltx_description_nextline");
    }
  }
  if !classes.is_empty() {
    props.insert("class", classes.join(" ").into());
  }

  if inline {
    item_joins::install(&hash)?;
  }

  // List-level `before` and `first` key code at list start (order per enumitem.sty:1030-1060 \enit@before …
  // \enit@first).
  let mut start_tokens = Vec::new();
  if let Some(before) = hash.get("before").and_then(argwrap_to_tokens)
    && !before.is_empty()
  {
    start_tokens = if inline {
      before.unlist()
    } else {
      before_code::before_list(before, enit_type, &mut props)
    };
  }
  if let Some(first) = hash.get("first").and_then(argwrap_to_tokens) {
    start_tokens.extend(first.unlist());
  }
  if !start_tokens.is_empty() {
    unread(Tokens::new(start_tokens));
  }

  let after = hash.get("after").and_then(argwrap_to_tokens);
  if inline {
    if let Some(after) = after {
      props.insert("after", Stored::Tokens(after));
    }
  } else {
    set_after_code(itype, after)?;
  }

  Ok(props)
}

/// enumitem.sty:633-652 and :685-700: an enumerate's short label with each mark of `\enit@marklist` (`a` `A` `i` `I`
/// `1`, and the document's `\SetEnumerateShortLabel`s, :641-652) replaced by its counter command, every occurrence
/// outside braces (`\enit@replace`, a delimited macro, reads none inside), the marks in their list's order.
fn enumerate_short_label(template: &Tokens) -> Result<Tokens> {
  let marklist = match lookup_definition(&T_CS!("\\enit@marklist"))? {
    Some(defn) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.unlist_ref().to_vec(),
      _ => Vec::new(),
    },
    None => Vec::new(),
  };
  let elt = T_CS!("\\enit@elt");
  let mut label = template.unlist_ref().to_vec();
  let mut rest = marklist.into_iter().peekable();
  while let Some(t) = rest.next() {
    if t != elt {
      continue;
    }
    let mut group = || -> Vec<Token> {
      let mut out = Vec::new();
      let mut depth = 0i32;
      for t in rest.by_ref() {
        match t.get_catcode() {
          Catcode::BEGIN if depth == 0 => {
            depth = 1;
            continue;
          },
          Catcode::BEGIN => depth += 1,
          Catcode::END if depth == 1 => return out,
          Catcode::END => depth -= 1,
          _ => {},
        }
        out.push(t);
      }
      out
    };
    let mark = group();
    let replacement = group();
    if mark.is_empty() {
      continue;
    }
    let mut replaced = Vec::with_capacity(label.len());
    let mut depth = 0i32;
    let mut i = 0;
    while i < label.len() {
      let t = label[i];
      if depth == 0 && label[i..].starts_with(&mark) {
        replaced.extend_from_slice(&replacement);
        i += mark.len();
        continue;
      }
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
      replaced.push(t);
      i += 1;
    }
    label = replaced;
  }
  Ok(Tokens::new(label))
}

/// A margin key's reading: a length stated, or one enumitem computes from the label (`*`, `!`; enumitem.sty:313-319).
enum Margin {
  Stated(Tokens),
  Computed(String),
}

/// The list's `margin` key (`leftmargin`, `rightmargin`) as written.
fn stated_margin(hash: &rustc_hash::FxHashMap<String, ArgWrap>, key: &str) -> Option<Margin> {
  let value = hash.get(key).and_then(argwrap_to_tokens)?;
  let text = value.to_string();
  match text.trim() {
    "" => None,
    flag @ ("*" | "!") => Some(Margin::Computed(flag.to_string())),
    _ => Some(Margin::Stated(value)),
  }
}

/// The list's `\leftmargin`, the one reading for its `\list` setup and its CSS: a `leftmargin` key, else `wide`'s or
/// `fullwidth`'s `\leftmargin\z@` (enumitem.sty:745-758, any `wide` value); a `leftmargin` before them is gone
/// (`merge_key`).
fn stated_leftmargin(hash: &rustc_hash::FxHashMap<String, ArgWrap>) -> Option<Margin> {
  stated_margin(hash, "leftmargin").or_else(|| {
    (hash.contains_key("wide") || hash.contains_key("fullwidth"))
      .then(|| Margin::Stated(TokenizeInternal!("0pt")))
  })
}

/// A `leftmargin` value we can safely place verbatim in a CSS length: a number
/// followed by a unit CSS shares with TeX (`pt`/`em`/`ex`/`cm`/`mm`/`in`, plus
/// CSS `px`/`rem`/`%`), or a bare `0`. Returns `None` for anything else — a raw
/// TeX macro / `\dimexpr` is not valid CSS, so it must not reach the stylesheet.
fn css_length(raw: &str) -> Option<String> {
  let s = raw.trim();
  for unit in ["pt", "px", "em", "ex", "rem", "cm", "mm", "in", "%"] {
    if let Some(num) = s.strip_suffix(unit)
      && num.parse::<f64>().is_ok()
    {
      return Some(s.to_string());
    }
  }
  // A bare number (e.g. `0`) is a valid CSS length only when it is zero.
  s.parse::<f64>()
    .ok()
    .filter(|n| *n == 0.0)
    .map(|_| s.to_string())
}

/// enumitem.sty:910-936 `\enit@normlabel` (`\lx@enit@normlabel`, defined in TeX below): in a group,
/// every counter command of the label list (`\enit@labellist`: the kernel's five and each
/// `\AddEnumerateCounter`) and `\value` read their next argument and put `{<usecounter>}` for a `*`;
/// the label is then expanded by `\protected@xdef`, braced (enumitem.sty:934, "as \ref is in the
/// global scope"). So `\roman{*}`, `\csname greek\endcsname*` and a
/// macro expanding to a counter command all star, and `**` stays text. Perl replaced every `*`
/// (enumitem.sty.ltxml:114-119). Repros: list-structure/{enumitem_label_star_is_read_by_expansion,
/// addenumeratecounter_reads_the_star}; witnesses 2605.17001, 2605.06065, moreenum-doc. Enumerate-type
/// lists only (`enumerate_type` in `begin_enum_itemize`): an itemize label such as a `\tikz` bullet does
/// not survive `\xdef` (list-structure/itemize_label_is_used_as_written).
fn normalize_label(label: &Tokens, usecounter: &str) -> Result<Tokens> {
  // `\lx@enit@label` starts as `\relax`, so a `\protected@xdef` that never assigns (an error
  // recovery) keeps the label as written rather than the previous list's.
  let mut toks = vec![
    T_CS!("\\global"),
    T_CS!("\\let"),
    T_CS!("\\lx@enit@label"),
    T_CS!("\\relax"),
    T_CS!("\\lx@enit@normlabel"),
    T_BEGIN!(),
  ];
  toks.extend(Explode!(usecounter));
  toks.push(T_END!());
  toks.push(T_BEGIN!());
  toks.extend(label.unlist_ref().iter().copied());
  toks.push(T_END!());
  digest(Tokens::new(toks))?;
  let defn = lookup_definition(&T_CS!("\\lx@enit@label"))?;
  // An `\xdef` body is balanced in TeX; ours is not only after an error recovery inside the label
  // (an unprotected `\tikz`, where pdflatex errors too), and an unbalanced `\the<ctr>` would end
  // the document with `Fatal:Stomach:Misdefined`: keep the label as written then.
  Ok(match defn.as_ref().and_then(|d| d.get_expansion()) {
    Some(ExpansionBody::Tokens(body)) if body.is_balanced() => body.clone(),
    _ => label.clone(),
  })
}

/// enumitem.sty:1127-1129 `\enit@endlist`: `after` runs inside a block list, before `\end`'s environment check, so the
/// list's own ends (`\end{itemize}`, `\enditemize`) read it first; a list of that name inside has its own back.
/// 2308.07061, 2312.04159, 2403.09760, 2308.08362, 2409.11864, 2504.01349.
fn set_after_code(name: &str, after: Option<Tokens>) -> Result<()> {
  let flag = s!("enumitem_after_{name}");
  let set = lookup_bool(&flag);
  if after.is_none() && !set {
    return Ok(());
  }
  assign_value(&flag, after.is_some(), None);
  let _unlocked = local_state_unlocked_guard(true);
  for end in [s!("\\end{{{name}}}"), s!("\\end{name}")] {
    let own = T_CS!(s!("\\lx@enit@own@{}", &end[1..]));
    let end = T_CS!(end);
    if !set {
      let_i(&own, &end, None);
    }
    match &after {
      Some(after) => {
        let code = Tokens!(after.clone(), own);
        def_macro(
          end,
          None,
          ExpansionBody::Closure(Rc::new(move |_args| Ok(code.clone()))),
          None,
        )?;
      },
      None => let_i(&end, &own, None),
    }
  }
  Ok(())
}

/// Perl: endEnumItemize($whatsit) — enumitem.sty.ltxml L121-126
fn end_enum_itemize(whatsit: &mut Whatsit) -> Result<Vec<Digested>> {
  if let Some(series) = whatsit.get_property("series") {
    let series_str = series.to_string();
    if !series_str.is_empty()
      && let Some(counter) = whatsit.get_property("counter")
    {
      let counter_str = counter.to_string();
      if let Ok(val) = counter_value(&counter_str) {
        assign_value(
          &s!("enumitem_series_{series_str}_last"),
          Stored::Number(val),
          Some(Scope::Global),
        );
      }
    }
  }
  if let Some(Stored::Tokens(after)) = whatsit.properties.get("after") {
    unread(after.clone());
  }
  Ok(Vec::new())
}

/// The store of `\setlist[<name>,<level>]`'s keys, enumitem's `\enit@@<name><roman level>`
/// (enumitem.sty:1597-1612): level 0 is every level of the list, the name `list` every list.
fn enumitem_defaults_key(name: &str, level: i64) -> String {
  match (name, level) {
    ("list", 0) => "enumitem_defaults".to_string(),
    (_, 0) => s!("enumitem_{name}_defaults"),
    _ => s!("enumitem_{name}{level}_defaults"),
  }
}

/// The `\setlist` name of a list binding: enumitem's inline lists (the `inline` option,
/// enumitem.sty:1796-1805) are `\newenvironment`s that run the base list's machinery under its
/// name, so `enumerate*` reads `\setlist[enumerate]`'s keys; there is no `\enitdp@enumerate*`.
fn enumitem_setlist_name(itype: &str) -> &str { itype.strip_prefix("inline@").unwrap_or(itype) }

/// enumitem.sty:1680-1685 `\enit@setlist@i`: an entry of `\setlist`'s names is a list when
/// `\enitdp@<entry>` is defined (the standard lists, `trivlist` and every `\newlist`), and a level
/// otherwise; `\setlist[enumerate*]` is a level ("Missing number") in enumitem too.
fn enumitem_is_list_name(name: &str) -> bool {
  matches!(name, "itemize" | "enumerate" | "description" | "trivlist")
    || has_value(&s!("enumitem_list_{name}"))
}

/// enumitem.sty:1597-1612 `\enit@saveset`: `\setlist`'s keys are stored as written, with a local `\def`, and
/// `\setlist*`'s appended to them; nothing in them is read before a list begins (`merged_enumitem_keyvals`). Perl's
/// `store_enumitem_defaults` (enumitem.sty.ltxml L228-237) reads each value here (2401.06320's never used `\widthof`).
fn store_enumitem_defaults(name: &str, keys: &Tokens, append: bool) {
  let stored = match lookup_value(name) {
    Some(Stored::Tokens(before)) if append => {
      let mut all = before.unlist();
      all.push(T_OTHER!(","));
      all.extend_from_slice(keys.unlist_ref());
      Tokens::new(all)
    },
    _ => keys.clone(),
  };
  assign_value(name, Stored::Tokens(stored), None);
}

/// A stored key list read as a list's own options are.
fn read_enumitem_keys(keys: Tokens) -> Result<KeyVals> {
  let keys = if has_value("enumitem@shortlabels") {
    mark_short_label(keys)
  } else {
    keys
  };
  let keys = author_keys::write_out(keys);
  reading_from_mouth(Mouth::default(), || {
    unread(Tokens!(T_BEGIN!(), keys, T_END!()));
    keyvals_aux(Some(T_END!()), KVSpec {
      prefix: Some("enumitem".to_string()),
      ..KVSpec::default()
    })
  })
}

/// Perl: merged_enumitem_keyvals($name, $level, $argkv) — enumitem.sty.ltxml L239-249
///
/// enumitem.sty:977-980 applies the stored keys of `list`, `list<\@listdepth>`, the list's
/// name, then the name at its level; Perl's took the first and the last two. The values are read here, where the list
/// begins (`store_enumitem_defaults`).
fn merged_enumitem_keyvals(
  name: &str,
  enit_type: i64,
  level: i64,
  listdepth: i64,
  argkv: Option<&KeyVals>,
) -> Result<rustc_hash::FxHashMap<String, ArgWrap>> {
  let mut hash = rustc_hash::FxHashMap::default();
  let mut merge = |keys: &KeyVals| -> Result<()> {
    for (key, value) in keys.get_pairs() {
      // The short label a key list begins with is its first key, `label=` (enumitem.sty:660-681 `\enit@first`): an
      // enumerate's with its `\SetEnumerateShortLabel` marks replaced (`(a)` → `(\alph*)`), any other list's as
      // written; a `label`/`label*` after it wins. As a label, it is the reference too (:519-521): `[(a)]` refers as
      // "(a)". Perl set it as the enumerate package's style (enumitem.sty.ltxml:88-93, `setEnumerationStyle`), whose
      // `\theenumi` is the bare "a" (KNOWN_PERL_ERRORS #808). Repro package-bindings/enumitem_shortlabel_ref.
      if key == SHORTLABEL_KEY {
        if let Some(template) = argwrap_to_tokens(value) {
          let label = if enit_type == 0 {
            enumerate_short_label(&template)?
          } else {
            template
          };
          merge_key(&mut hash, "label", ArgWrap::Tokens(label));
        }
      } else {
        merge_key(&mut hash, key, value.clone());
      }
    }
    Ok(())
  };

  let name = enumitem_setlist_name(name);
  for stored in [
    enumitem_defaults_key("list", 0),
    enumitem_defaults_key("list", listdepth),
    enumitem_defaults_key(name, 0),
    enumitem_defaults_key(name, level),
  ] {
    if let Some(Stored::Tokens(keys)) = lookup_value(&stored)
      && !keys.is_empty()
    {
      merge(&read_enumitem_keys(keys)?)?;
    }
  }
  // The list's own keys last (highest priority)
  if let Some(kv) = argkv {
    merge(kv)?;
  }
  Ok(hash)
}

/// A key merged as enumitem applies it, in order: `wide` and `fullwidth` set `\leftmargin\z@` (enumitem.sty:745-758),
/// over a `leftmargin` before them, a `\setlist`'s too (`stated_leftmargin`); `style=multiline` sets the `parleft`
/// alignment (:476-478), which a later `style` keeps and a later `align` replaces.
fn merge_key(hash: &mut rustc_hash::FxHashMap<String, ArgWrap>, key: &str, value: ArgWrap) {
  if is_multiline_style(key, &value) {
    hash.insert(
      "align".to_string(),
      ArgWrap::Tokens(TokenizeInternal!("parleft")),
    );
  }
  if matches!(key, "wide" | "fullwidth") {
    hash.remove("leftmargin");
  }
  // `font` and `format` are one key, `\enit@format` (:446-451), as `label` and `label*` are, `\@itemlabel` (:519-521):
  // the later one wins.
  if matches!(key, "font" | "format") {
    hash.remove("font");
    hash.remove("format");
  }
  if matches!(key, "label" | "label*") {
    hash.remove("label");
    hash.remove("label*");
  }
  // `before*`, `after*`, `first*` add to the code set so far (:692-720).
  if let Some(base @ ("before" | "after" | "first")) = key.strip_suffix('*') {
    let mut code = hash
      .get(base)
      .and_then(argwrap_to_tokens)
      .unwrap_or_default()
      .unlist();
    code.extend(argwrap_to_tokens(&value).unwrap_or_default().unlist());
    hash.insert(base.to_string(), ArgWrap::Tokens(Tokens::new(code)));
    return;
  }
  hash.insert(key.to_string(), value);
}

/// `style=multiline`, which is `align=parleft` and `labelwidth=!` (enumitem.sty:476-478).
fn is_multiline_style(key: &str, value: &ArgWrap) -> bool {
  key == "style"
    && argwrap_to_tokens(value).is_some_and(|style| style.to_string().trim() == "multiline")
}

/// A key's value as written, trimmed.
fn key_value(hash: &rustc_hash::FxHashMap<String, ArgWrap>, key: &str) -> Option<String> {
  hash
    .get(key)
    .and_then(argwrap_to_tokens)
    .map(|value| value.to_string().trim().to_string())
}

/// Helper: convert ArgWrap to Option<Tokens>
fn argwrap_to_tokens(aw: &ArgWrap) -> Option<Tokens> {
  match aw {
    ArgWrap::Tokens(t) => Some(t.clone()),
    ArgWrap::None => None,
    _ => Some(mouth::tokenize_internal(TeXString::assembled(
      aw.to_string(),
    ))),
  }
}

/// Perl: \newlist{name}{type}{maxdepth} — enumitem.sty.ltxml L184-206
fn newlist_impl(listname: &str, listtype: &str, maxdepth: i32) -> Result<()> {
  let (basetype, is_inline) = if let Some(base) = listtype.strip_suffix('*') {
    (base.to_string(), true)
  } else {
    (listtype.to_string(), false)
  };

  let elementname = if is_inline {
    s!("inline-{basetype}")
  } else {
    basetype.clone()
  };

  // enumitem's `\enitdp@<name>`: `\setlist` now takes the name as a list (`enumitem_is_list_name`).
  assign_value(&s!("enumitem_list_{listname}"), true, Some(Scope::Global));

  // Create counters for each depth level
  for d in 1..=(maxdepth as i64) {
    let ctr_name = s!("{listname}{}", roman_aux(d));
    new_counter(&ctr_name, "", None)?;
  }

  // Hook up to item command
  let item_source = if is_inline {
    s!("\\lx@inline@{basetype}@item")
  } else {
    s!("\\lx@{basetype}@item")
  };
  let_i(
    &T_CS!(s!("\\lx@{listname}@item")),
    &T_CS!(item_source),
    Some(Scope::Global),
  );

  // Create the environment
  let env_cs = T_CS!(s!("\\begin{{{listname}}}"));
  let paramlist = parse_parameters("EnumitemKeyVals", &env_cs, true)?;

  let elem_open = s!("ltx:{elementname}");
  let elem_close = elem_open.clone();
  let replacement: ReplacementClosure = Rc::new(move |document, _args, props| {
    if !is_inline {
      return before_code::construct_list(document, &elem_open, props);
    }
    let mut av: HashMap<String, String> = HashMap::default();
    if let Some(id) = props.get("id") {
      av.insert("xml:id".into(), id.to_string());
    }
    document.open_element(&elem_open, Some(av), None)?;
    if let Some(body) = props.get("body") {
      let digested_opt: Option<Digested> = body.into();
      if let Some(ref digested) = digested_opt {
        document.absorb(digested, None)?;
      }
    }
    document.close_element(&elem_close)?;
    Ok(())
  });

  let ln = listname.to_string();
  let enit_type = match basetype.as_str() {
    "enumerate" => 0,
    "description" => 2,
    _ => 1,
  };
  let properties: PropertiesClosure = Rc::new(move |args| {
    let kv = extract_keyvals(args);
    begin_enum_itemize(&ln, &ln, enit_type, is_inline, kv.as_ref())
  });

  // Perl #2798: a block list ends with \par; an INLINE list must NOT \par
  // (it would break the surrounding paragraph) — mirrors the standard
  // itemize*/enumerate*/description* inline envs, which carry no before_digest_end.
  // No \par in before_digest_end: Perl list environments have none — an
  // isolated Digest(\par) resets MODE to the bound vertical mode, which
  // DEFUSES the env-end leave_horizontal_internal repack; item text then
  // stays as bare char boxes and the vertical sizer stacks each as a line
  // (952pt for a 16-word item; witness 2605.02240's 12000pt tcolorbox
  // frames). endMode does the repacking, exactly like Perl.
  let before_digest_end: Vec<BeforeDigestClosure> = if is_inline {
    vec![Rc::new(item_joins::finish)]
  } else {
    Vec::new()
  };

  let after_digest_body: DigestionClosure =
    Rc::new(|whatsit: &mut Whatsit| end_enum_itemize(whatsit));

  let options = ConstructorOptions {
    // Perl #2798: inline lists are inline blocks (internal_vertical but NO
    // leaveHorizontal — they stay inside the surrounding paragraph).
    mode: Some(
      if is_inline {
        "inline_internal_vertical"
      } else {
        "internal_vertical"
      }
      .into(),
    ),
    locked: true,
    properties,
    before_digest_end,
    after_digest_body: vec![after_digest_body],
    ..Default::default()
  };
  def_environment(listname.to_string(), paramlist, Some(replacement), options);
  Ok(())
}

/// Extract KeyVals from a digested argument
/// The internal key under which `EnumitemKeyVals` passes a short label.
const SHORTLABEL_KEY: &str = "lx@shortlabel";

/// enumitem.sty:660-681 `\enit@first`, run by the `shortlabels` option
/// (:1787-1794): the first element of a list's key list, when it holds no `=`
/// and names no enumitem key, is a label template, which enumitem sets as
/// `label=`. Read as a key, `[(a)]` raised "unknown KeyVals key '(a)'".
fn mark_short_label(list: Tokens) -> Tokens {
  let toks = list.unlist();
  let mut depth = 0i32;
  let mut end = toks.len();
  for (i, t) in toks.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      Catcode::OTHER if depth == 0 && *t == T_OTHER!(",") => {
        end = i;
        break;
      },
      _ => {},
    }
  }
  let first = &toks[..end];
  let key = Tokens::new(first.to_vec()).to_string();
  let key = key.trim();
  if key.is_empty() || first.contains(&T_OTHER!("=")) || author_keys::is_known(key) {
    return Tokens::new(toks);
  }
  let mut marked = mouth::tokenize_internal(TeXString::assembled(s!("{SHORTLABEL_KEY}="))).unlist();
  marked.push(T_BEGIN!());
  marked.extend_from_slice(first);
  marked.push(T_END!());
  marked.extend_from_slice(&toks[end..]);
  Tokens::new(marked)
}

fn extract_keyvals(args: &[Option<Digested>]) -> Option<KeyVals> {
  args.first().and_then(|a| {
    a.as_ref().and_then(|d| {
      if let DigestedData::KeyVals(kv) = d.data() {
        Some((**kv).clone())
      } else {
        None
      }
    })
  })
}

#[rustfmt::skip]
LoadDefinitions!({
  // Package Options
  DeclareOption!("shortlabels", {
    AssignValue!("enumitem@shortlabels" => true);
  });
  DeclareOption!("inline", {
    AssignValue!("enumitem@inline" => true);
  });
  DeclareOption!("loadonly", {
    AssignValue!("enumitem@loadonly" => true);
  });
  ProcessOptions!();

  // enumitem.sty:108-117 `\enitkv@key{prefix}{key}[default]{code}` — the
  // package's private keyval clone, used by classes to add list keys
  // (verifica.cls:307 `\enitkv@key{}{fattorevf}{\fattorevf{#1}}`). The keys
  // here live in keyval's `enumitem` set, so route it to `\define@key`
  // (the `[default]{code}` tail is read by `\define@key` itself).
  RequirePackage!("keyval");
  DefMacro!("\\enitkv@key{}{}", "\\define@key{enumitem}{#2}");

  // A list's `[keys]`, with enumitem's short label marked when `shortlabels` is on.
  DefParameterType!(EnumitemKeyVals, sub[_inner, _extra] {
    if if_next(T_OTHER!("["))? {
      let short_labels = has_value("enumitem@shortlabels");
      if short_labels || author_keys::any() {
        let mut list = read_optional(None)?.unwrap_or(Tokens!());
        if short_labels {
          list = mark_short_label(list);
        }
        let mut again = vec![T_OTHER!("[")];
        again.extend(author_keys::write_out(list).unlist());
        again.push(T_OTHER!("]"));
        unread(Tokens::new(again));
      }
      Some(keyvals_aux(Some(T_OTHER!("]")), KVSpec {
        prefix: Some("enumitem".to_string()),
        ..KVSpec::default()
      })?)
    } else {
      None
    }
  }, optional => true,
  reversion => sub[arg, _inner, _extra] {
    Ok(Tokens!(T_OTHER!("["), Tokens::new(arg).revert(), T_OTHER!("]")))
  });

  // enumitem.sty:281-296 `\enit@calcset`: `*` and `!` ask for a computed length, any other value is one.
  DefParameterType!(EnumitemLength, sub[_inner, _extra] {
    match read_token()? {
      Some(flag) if flag == T_OTHER!("*") || flag == T_OTHER!("!") => ArgWrap::Tokens(Tokens!(flag)),
      first => {
        if let Some(first) = first {
          unread_one(first);
        }
        read_dimension()?.into()
      },
    }
  });

  // KeyVals
  DefKeyVal!("enumitem", SHORTLABEL_KEY, "UndigestedKey");
  DefKeyVal!("enumitem", "label", "UndigestedKey");
  DefKeyVal!("enumitem", "label*", "UndigestedKey");
  DefKeyVal!("enumitem", "ref", "UndigestedKey");
  DefKeyVal!("enumitem", "font", "UndigestedKey");
  DefKeyVal!("enumitem", "format", "UndigestedKey");
  DefKeyVal!("enumitem", "start", "Number");
  DefKeyVal!("enumitem", "series", "UndigestedKey");
  DefKeyVal!("enumitem", "resume", "", "noseries");
  DefKeyVal!("enumitem", "resume*", "", "noseries");
  DefKeyVal!("enumitem", "style", "UndigestedKey");
  DefKeyVal!("enumitem", "itemjoin", "UndigestedKey");
  DefKeyVal!("enumitem", "itemjoin*", "UndigestedKey");
  DefKeyVal!("enumitem", "afterlabel", "UndigestedKey");
  DefKeyVal!("enumitem", "mode", "UndigestedKey");
  DefKeyVal!("enumitem", "align", "UndigestedKey");
  DefKeyVal!("enumitem", "labelindent", "EnumitemLength");
  // enumitem.sty:139 `\newlength\labelindent`, the list's label indent, which documents set directly
  // (`\labelindent=10pt`; run 340: 51 first errors, witnesses 2508.14310, 2103.17124, 2411.13397); and
  // :969 `\let\enit@format\@firstofone`, the `font` key's label format (:448-451), which classes' own
  // `\makelabel`s apply (`\def\bj@list@makelabel#1{\hfill\enit@format{#1}}`; run 340: 55 first
  // errors, witnesses 2406.17390, 2407.18801, 2204.10359). Layout only here, at their defaults. The
  // IEEEtran class binding has `\labelindent` already (its `\IEEElabelindent`), which stays.
  RawTeX!(r"\@ifundefined{labelindent}{\newlength\labelindent}{}\let\enit@format\@firstofone");
  DefKeyVal!("enumitem", "left", "Dimension");
  DefKeyVal!("enumitem", "leftmargin", "UndigestedKey");
  DefKeyVal!("enumitem", "itemindent", "EnumitemLength");
  DefKeyVal!("enumitem", "labelsep", "EnumitemLength");
  DefKeyVal!("enumitem", "labelwidth", "EnumitemLength");
  DefKeyVal!("enumitem", "widest", "UndigestedKey");
  DefKeyVal!("enumitem", "beginpenalty", "Number");
  DefKeyVal!("enumitem", "midpenalty", "Number");
  DefKeyVal!("enumitem", "endpenalty", "Number");
  DefKeyVal!("enumitem", "noitemsep", "", "true");
  DefKeyVal!("enumitem", "nolistsep", "", "true");
  DefKeyVal!("enumitem", "nosep", "", "true");
  DefKeyVal!("enumitem", "before", "UndigestedKey");
  DefKeyVal!("enumitem", "before*", "UndigestedKey");
  DefKeyVal!("enumitem", "after", "UndigestedKey");
  DefKeyVal!("enumitem", "after*", "UndigestedKey");
  // Spacing keyvals (Perl L160-175) — ignored for HTML but must be recognized
  DefKeyVal!("enumitem", "topsep", "Dimension");
  DefKeyVal!("enumitem", "partopsep", "Dimension");
  DefKeyVal!("enumitem", "parsep", "Dimension");
  DefKeyVal!("enumitem", "itemsep", "Dimension");
  DefKeyVal!("enumitem", "listparindent", "Dimension");
  DefKeyVal!("enumitem", "rightmargin", "Dimension");
  DefKeyVal!("enumitem", "wide", "", "true");
  // (enumitem.sty:754, deprecated for `wide`)
  DefKeyVal!("enumitem", "fullwidth", "", "true");
  DefKeyVal!("enumitem", "first", "UndigestedKey");
  DefKeyVal!("enumitem", "first*", "UndigestedKey");

  // Each list locally resets `\makelabel` (latex.ltx:16061/16072) — see the
  // matching note on `{itemize}` in latex_constructs.rs.
  if !has_value("enumitem@loadonly") {
    DefEnvironment!("{itemize} EnumitemKeyVals",
      sub[document, _args, props] {
        before_code::construct_list(document, "ltx:itemize", props)
      },
      before_digest => { def_macro_identity("\\makelabel{}")?; },
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("itemize", "@item", 1, false, kv.as_ref())
      },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      mode => "internal_vertical",
      locked => true
    );
    DefEnvironment!("{enumerate} EnumitemKeyVals",
      sub[document, _args, props] {
        before_code::construct_list(document, "ltx:enumerate", props)
      },
      before_digest => { def_macro_identity("\\makelabel{}")?; },
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("enumerate", "enum", 0, false, kv.as_ref())
      },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      mode => "internal_vertical",
      locked => true
    );
    DefEnvironment!("{description} EnumitemKeyVals",
      sub[document, _args, props] {
        before_code::construct_list(document, "ltx:description", props)
      },
      before_digest => { Let!("\\makelabel", "\\descriptionlabel"); },
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("description", "@desc", 2, false, kv.as_ref())
      },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      mode => "internal_vertical",
      locked => true
    );
  }

  if has_value("enumitem@inline") {
    DefEnvironment!("{itemize*} EnumitemKeyVals",
      "<ltx:inline-itemize xml:id='#id' class='#class' cssstyle='#cssstyle'>#body</ltx:inline-itemize>",
      before_digest => { def_macro_identity("\\makelabel{}")?; },
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("inline@itemize", "@item", 1, true, kv.as_ref())
      },
      before_digest_end => { item_joins::finish()? },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      // Perl #2798: inline lists are inline blocks — internal_vertical but NO
      // leaveHorizontal (they stay inside the surrounding paragraph).
      mode => "inline_internal_vertical"
    );
    DefEnvironment!("{enumerate*} EnumitemKeyVals",
      "<ltx:inline-enumerate xml:id='#id' class='#class' cssstyle='#cssstyle'>#body</ltx:inline-enumerate>",
      before_digest => { def_macro_identity("\\makelabel{}")?; },
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("inline@enumerate", "enum", 0, true, kv.as_ref())
      },
      before_digest_end => { item_joins::finish()? },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      // Perl #2798: inline lists stay inside the surrounding paragraph.
      mode => "inline_internal_vertical"
    );
    DefEnvironment!("{description*} EnumitemKeyVals",
      "<ltx:inline-description xml:id='#id' class='#class' cssstyle='#cssstyle'>#body</ltx:inline-description>",
      properties => sub[args] {
        let kv = extract_keyvals(args);
        begin_enum_itemize("inline@description", "@desc", 2, true, kv.as_ref())
      },
      before_digest_end => { item_joins::finish()? },
      after_digest_body => sub[whatsit] { end_enum_itemize(whatsit) },
      // Perl #2798: inline lists stay inside the surrounding paragraph.
      mode => "inline_internal_vertical"
    );
  }

  // \newlist{name}{type}{maxdepth} — Perl: enumitem.sty.ltxml L184-206, which reads the three as written.
  // enumitem.sty:1735-1765 `\enit@newlist` puts the name and the type in `\csname`s and an `\edef` and the depth in a
  // `\setcounter`: `\newlist{enum\thmlabel}{enumerate}{2}` (2305.03559, 2311.18431), a depth `\value{dd}`.
  DefPrimitive!("\\newlist{}{}{Number}", sub[(listname, listtype, maxdepth)] {
    let listname = Expand!(listname).to_string();
    let listtype = Expand!(listtype).to_string();
    if listname.trim().is_empty() {
      // TeX stops at `\newenvironment{}` (`\begin` redefined: "Missing \begin{document}" without end).
      Error!("expected", "\\newlist", "the list's name is empty; no list is defined");
    } else {
      newlist_impl(&listname, &listtype, i32::try_from(maxdepth.value_of()).unwrap_or(4))?;
    }
  });
  Let!("\\renewlist", "\\newlist");

  // \setlist[names]{keyvals} — Perl: enumitem.sty.ltxml L210-221, which took the first name as
  // the list and the rest as its levels. enumitem.sty:1674-1696 `\enit@setlist@i` sorts each
  // entry into lists and levels (`enumitem_is_list_name`), defaults them to `list` and level 0,
  // and stores the keys for every list at every level; `\setlist[itemize,enumerate]` sets both
  // lists (2605.00593). `\setlist*` appends to the stored keys where `\setlist` replaces them
  // (enumitem.sty:1597-1612 `\enit@saveset`); Perl's binding had no star, so
  // `\setlist*[inlinelist,1]{…}` (hep-text.sty L74) errored and leaked the `*`.
  // The names are expanded before they are sorted (enumitem.sty:1678 `\protected@edef\enit@a{#2}`):
  // `\def\@listenv{enumerate}\setlist[\@listenv,\@listdep]{…}` (2605.31510's clevethm.sty).
  // The star may also follow the names (enumitem.sty:1661-1667 `\enit@setlist@n`/`\enit@setlist@x`, "Let's accept
  // \setlist[]*{}, too, because an error in <=3.5.1"): after `[…]` an `\@ifstar` — which passes spaces, as
  // `\@ifnextchar` does — makes it append. `\setlist[enumerate]*{label=(\arabic*)}` (arXiv 2303.05244, rc_struct3
  // X1; Perl's binding read the `*` as the keys, "Missing keyval arguments"). Guard:
  // `perfect_kernel_batch69b::setlist_star_after_the_names`.
  DefMacro!("\\setlist OptionalMatch:* Optional", sub[(star, names)] {
    let Some(names) = names else {
      return Ok(Tokens::new(match star {
        Some(_) => vec![T_CS!("\\lx@enit@setlist"), T_OTHER!("*")],
        None => vec![T_CS!("\\lx@enit@setlist")],
      }));
    };
    let call = |star: bool| {
      let mut out = vec![T_CS!("\\lx@enit@setlist")];
      if star {
        out.push(T_OTHER!("*"));
      }
      out.push(T_OTHER!("["));
      out.extend_from_slice(names.unlist_ref());
      out.push(T_OTHER!("]"));
      out
    };
    let mut out = vec![T_CS!("\\@ifstar"), T_BEGIN!()];
    out.extend(call(true));
    out.push(T_END!());
    out.push(T_BEGIN!());
    out.extend(call(star.is_some()));
    out.push(T_END!());
    Ok(Tokens::new(out))
  });
  DefPrimitive!("\\lx@enit@setlist OptionalMatch:* Optional {}", sub[(star, names, keys)] {
    let names = match names {
      Some(t) => Expand!(t).to_string(),
      None => String::new(),
    };
    let mut lists: Vec<String> = Vec::new();
    let mut levels: Vec<i64> = Vec::new();
    for entry in names.split(',').map(str::trim).filter(|e| !e.is_empty()) {
      if enumitem_is_list_name(entry) {
        lists.push(entry.to_string());
      } else if let Ok(level) = entry.parse::<i64>() {
        levels.push(level);
      } else {
        // `\setcounter{enit@cnt}{<entry>}` (enumitem.sty:1598): not a number.
        Error!("expected", "\\setlist", &s!("'{entry}' is neither a list nor a level"));
      }
    }
    if lists.is_empty() {
      lists.push("list".to_string());
    }
    if levels.is_empty() {
      levels.push(0);
    }
    for list in &lists {
      for &level in &levels {
        store_enumitem_defaults(&enumitem_defaults_key(list, level), &keys, star.is_some());
      }
    }
  });

  before_code::load_definitions()?;
  item_joins::load_definitions()?;

  // Obsolete shorthands
  // enumitem.sty:1700-1705: `\newcommand\setenumerate[1][0]{\setlist[enumerate,#1]}` — the level
  // defaults to 0, all levels (2605.01646 `\setenumerate[0]{…}`).
  DefMacro!("\\setitemize[Default:0]", "\\setlist[itemize,#1]");
  DefMacro!("\\setenumerate[Default:0]", "\\setlist[enumerate,#1]");
  DefMacro!("\\setdescription[Default:0]", "\\setlist[description,#1]");
  DefMacro!("\\setdisplayed[Default:0]", "\\setlist[trivlist,#1]");

  // \restartlist — Perl enumitem.sty.ltxml L128-140 uses `DefMacro` with a
  // side-effect sub returning undef (empty expansion). Match that kind:
  // macro-level so the reset happens during gullet expansion, consistent
  // with how Perl dispatches `\restartlist` inside `\begin{enumerate}`.
  // enumitem.sty:421-426's body reaches a `\let` before it acts, where a number
  // scan ends; this closure reset the counters in the scan's look-ahead
  // (`peeks_by_futurelet`; Perl Fatals there). Guard:
  // `sweep125_roots::binding_assignments_wait_for_a_number_scan`.
  // The name is a `\csname` operand (enumitem.sty:421-426), so a macro in it is expanded.
  DefMacro!("\\restartlist{}", sub[(listname)] {
    let listname = Expand!(listname).to_string();
    let counter = match listname.as_str() {
      "enumerate" => "enum",
      "itemize" => "@item",
      "description" => "@desc",
      _ => &listname,
    };
    for i in 1_i64..=6 {
      let r = roman_aux(i);
      let ctr_name = s!("{counter}{r}");
      if lookup_definition(&T_CS!(s!("\\c@{ctr_name}"))).ok().flatten().is_some() {
        SetCounter!(ctr_name, Number(0));
      }
    }
    Ok(Tokens!())
  }, peeks_by_futurelet => true);

  // Not-yet-handled bits
  def_macro_noop("\\SetLabelAlign{}{}")?;
  def_macro_noop("\\EnumitemId")?;
  DefPrimitive!("\\SetEnumitemKey{}{}", sub[(name, keys)] { author_keys::define_key(name, keys)?; });
  DefPrimitive!("\\SetEnumitemValue{}{}{}", sub[(key, name, value)] { author_keys::define_value(key, name, value)?; });
  // enumitem.sty:633-652, the short label marks an enumerate's short label replaces (`enumerate_short_label`).
  RawTeX!(r"\let\enit@marklist\@empty
  \newcommand\SetEnumerateShortLabel[2]{\let\enit@a\@empty
    \def\enit@elt##1##2{\def\enit@b{#1}\def\enit@c{##1}\ifx\enit@b\enit@c\else
      \expandafter\def\expandafter\enit@a\expandafter{\enit@a\enit@elt{##1}{##2}}\fi}%
    \enit@marklist
    \expandafter\def\expandafter\enit@a\expandafter{\enit@a\enit@elt{#1}{#2}}%
    \let\enit@marklist\enit@a}
  \SetEnumerateShortLabel{a}{\alph*}\SetEnumerateShortLabel{A}{\Alph*}\SetEnumerateShortLabel{i}{\roman*}
  \SetEnumerateShortLabel{I}{\Roman*}\SetEnumerateShortLabel{1}{\arabic*}");
  def_macro_noop("\\SetEnumitemSize{}{}")?;
  // enumitem.sty:575-598 `\@ifstar\enit@addcounter@s\enit@addcounter`: the command and its
  // internal form join the label list (a local `\edef`, :582), starred or not. Perl's `{}{}{}`
  // (enumitem.sty.ltxml:255) read the star as the command and typeset the width sample ("9").
  // `\lx@enit@normlabel` is enumitem.sty:910-936 `\enit@normlabel`, reading the counter name from
  // its first argument where enumitem reads `\@enumctr`, and leaving its result in `\lx@enit@label`.
  RawTeX!(r"\def\lx@enit@labellist{\lx@enit@elt\arabic\@arabic\lx@enit@elt\alph\@alph
  \lx@enit@elt\Alph\@Alph\lx@enit@elt\roman\@roman\lx@enit@elt\Roman\@Roman}
\def\lx@enit@addcounter#1#2{\expandafter\def\expandafter\lx@enit@labellist\expandafter{%
  \lx@enit@labellist\lx@enit@elt#1#2}}
\def\lx@enit@refstar@i#1#2{\if*#2\@empty\noexpand#1{\lx@enit@ctr}\else\noexpand#1{#2}\fi}
\def\lx@enit@refstar@ii#1#2{\if*#2\@empty\noexpand\the\noexpand#1{\lx@enit@ctr}\else
  \noexpand\the\noexpand#1{#2}\fi}
\def\lx@enit@refstar#1#2{\def#1{\lx@enit@refstar@i#1}\def#2{\lx@enit@refstar@i#2}}
\def\lx@enit@normlabel#1#2{\begingroup\def\lx@enit@ctr{#1}%
  \def\value{\lx@enit@refstar@ii\value}\let\lx@enit@elt\lx@enit@refstar\lx@enit@labellist
  \protected@xdef\lx@enit@label{{#2}}\endgroup}");
  DefMacro!("\\AddEnumerateCounter OptionalMatch:* {}{}{}", "\\lx@enit@addcounter{#2}{#3}");

  // enumitem `\setlistdepth{n}`: the list-depth budget is presentation-only for XML.
  // `\renewlist` stays `\newlist` (above; enumitem.sty:1730-1731 run the same `\enit@newlist`), so
  // its list is registered for `\setlist[<name>]` — ctxdoc.cls `\renewlist{tablenotes}`, fdudoc.cls.
  def_macro_noop("\\setlistdepth{}")?;
});

#[cfg(test)]
mod tests {
  use super::css_length;

  /// The `leftmargin` → CSS-length sanitizer (issue #559): keep number+unit and
  /// bare `0`, drop everything else (bare non-zero, raw TeX macros/`\dimexpr`) so
  /// nothing invalid reaches the stylesheet's `--ltx-enum-leftmargin`.
  #[test]
  fn css_length_accepts_only_safe_lengths() {
    for ok in [
      "2em", "0pt", "3cm", "1.5em", "10px", "50%", "0.25in", "-1em",
    ] {
      assert_eq!(css_length(ok), Some(ok.to_string()), "{ok} should pass");
    }
    assert_eq!(css_length("0"), Some("0".to_string()));
    for bad in [
      "*",
      "\\parindent",
      "\\dimexpr 2em",
      "5",
      "auto",
      "",
      "em",
      "2 em",
    ] {
      assert_eq!(css_length(bad), None, "{bad:?} should be rejected");
    }
  }
}
