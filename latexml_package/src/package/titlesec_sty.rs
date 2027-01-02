use latexml_core::{
  definition::origin::{DefinitionOrigin, with_origin},
  keyval::split_keyval_items,
};

use crate::prelude::*;

// Perl titlesec.sty.ltxml L35-40: titlesec "shape" option → CSS class.
// Rust inlines the same four-entry map at each lookup site so both
// primitives reference a single source of truth.
fn titlesec_shape_class(shape: &str) -> Option<&'static str> {
  match shape {
    "runin" => Some("ltx_runin"),
    "frame" => Some("ltx_framed ltx_framed_rectangle"),
    "rightmargin" => Some("ltx_align_right"),
    "leftmargin" => Some("ltx_align_left"),
    _ => None,
  }
}

/// Whether `tokens` hold a parameter reference: a `#` not escaped as `##`, which an inner
/// definition in a title format may use (tex.web §476-479).
fn has_parameter_reference(tokens: &[Token]) -> bool {
  let mut tokens = tokens.iter().peekable();
  while let Some(t) = tokens.next() {
    if t.get_catcode() == Catcode::PARAM {
      if tokens
        .peek()
        .is_some_and(|next| next.get_catcode() == Catcode::PARAM)
      {
        tokens.next();
      } else {
        return true;
      }
    }
  }
  false
}

/// `\lx@titlesec@ifholds{<sec>}{<held>}{<released>}`, a heading part decided when the heading is set.
fn held_by_titlesec(sec: &str, held: Vec<Token>, released: Vec<Token>) -> Tokens {
  let mut tokens = vec![T_CS!("\\lx@titlesec@ifholds"), T_BEGIN!()];
  tokens.extend(Explode!(sec));
  tokens.push(T_END!());
  for part in [held, released] {
    tokens.push(T_BEGIN!());
    tokens.extend(part);
    tokens.push(T_END!());
  }
  Tokens::new(tokens)
}

/// The first `n` undelimited arguments in `tokens`, as TeX reads them (tex.web §392-399: spaces skipped, a group's
/// contents, else one token), and what follows them; `None` when the list runs out or meets an unbalanced `}`.
fn undelimited_args(tokens: &[Token], n: usize) -> Option<(Vec<Vec<Token>>, &[Token])> {
  let (mut args, mut rest) = (Vec::with_capacity(n), tokens);
  for _ in 0..n {
    rest = &rest[rest
      .iter()
      .take_while(|t| t.get_catcode() == Catcode::SPACE)
      .count()..];
    let (first, after) = rest.split_first()?;
    match first.get_catcode() {
      Catcode::END => return None,
      Catcode::BEGIN => {
        let mut depth = 0usize;
        let close = after.iter().position(|t| match t.get_catcode() {
          Catcode::BEGIN => {
            depth += 1;
            false
          },
          Catcode::END if depth == 0 => true,
          Catcode::END => {
            depth -= 1;
            false
          },
          _ => false,
        })?;
        args.push(after[..close].to_vec());
        rest = &after[close + 1..];
      },
      _ => {
        args.push(vec![*first]);
        rest = after;
      },
    }
  }
  Some((args, rest))
}

/// Defines `\ttlf@<key>` = `\ttlh@<shape>{format}{label}{sep}{before}{after}`, the record titlesec keeps of a title
/// format (titlesec.sty:676-683, :713-723), which a document may read as data (2605.12333, 2606.11041 take its format
/// with `\@secondofsix`); under `explicit` it takes the title as `#1`. A shape first used makes `\ttlh@<shape>` its
/// `\ttlhx@<shape>` (:700-712).
fn define_ttlf(key: &str, shape: &str, items: [&[Token]; 5], takes_title: bool) -> Result<()> {
  let shape = if shape.is_empty() { "hang" } else { shape };
  let ttlh = T_CS!(s!("\\ttlh@{shape}"));
  if lookup_meaning(&ttlh).is_none()
    && let Some(shared) = lookup_meaning(&T_CS!(s!("\\ttlhx@{shape}")))
  {
    assign_meaning(&ttlh, shared, Some(Scope::Global));
  }
  let mut body = vec![ttlh];
  for item in items {
    body.push(T_BEGIN!());
    body.extend_from_slice(item);
    body.push(T_END!());
  }
  let params = if takes_title {
    convert_latex_args(1, None)?
  } else {
    None
  };
  def_macro(T_CS!(s!("\\ttlf@{key}")), params, Tokens::new(body), None)
}

/// `\titleformat*`'s record (titlesec.sty:672-683 `\ttl@format@si`): `\ttlf@<sec>` with `format` for its second item,
/// defined as `\lx@titlesec@star@ttlf`; `false` when there is no five-item record to change (titlesec errs, "Not
/// allowed in `easy' settings", :674-678).
fn ttl_format_si(sec: &str, format: &Tokens) -> Result<bool> {
  let Some(Stored::Expandable(old)) = lookup_meaning(&T_CS!(s!("\\ttlf@{sec}"))) else {
    return Ok(false);
  };
  let Some(ExpansionBody::Tokens(body)) = old.get_expansion() else {
    return Ok(false);
  };
  let Some((shape, rest)) = body.unlist_ref().split_first() else {
    return Ok(false);
  };
  let Some((items, [])) = undelimited_args(rest, 5) else {
    return Ok(false);
  };
  let mut new = vec![*shape, T_BEGIN!()];
  new.extend(format.unlist_ref().iter().copied());
  new.push(T_END!());
  for item in &items[1..] {
    new.push(T_BEGIN!());
    new.extend_from_slice(item);
    new.push(T_END!());
  }
  def_macro(
    T_CS!("\\lx@titlesec@star@ttlf"),
    old.get_parameters().cloned(),
    Tokens::new(new),
    None,
  )?;
  Ok(true)
}

/// The sectioning commands titlesec takes over at its load (titlesec.sty:1640-1677 `\titleclass`).
const TITLESEC_CLASSED: [&str; 5] = [
  "section",
  "subsection",
  "subsubsection",
  "paragraph",
  "subparagraph",
];

/// Whether `\<sec>` is still titlesec's: a later definition of it whose body calls `\@startsection` (a document's or
/// class's `\renewcommand\section{\@startsection…}`, kept as `\lx@dropped@<sec>` behind the kernel's lock; sectsty's
/// load under its classes, sectsty.sty:298-362) is LaTeX's own heading, which titlesec's formats never reach. Witnesses 1910.11159,
/// 2005.02481 (a format whose label is the next `\titleformat`), 2005.06700 (sectsty); Perl keeps the formats
/// (KNOWN_PERL_ERRORS #1317).
fn titlesec_holds(sec: &str) -> bool {
  if !TITLESEC_CLASSED.contains(&sec) {
    return true;
  }
  if lookup_bool(&s!("titlesec_released@{sec}")) {
    return false;
  }
  let Some(Stored::Expandable(now)) = lookup_meaning(&T_CS!(s!("\\lx@dropped@{sec}"))) else {
    return true;
  };
  let Some(ExpansionBody::Tokens(body)) = now.get_expansion() else {
    return true;
  };
  let body = body.unlist_ref();
  // (a definition titlesec's own load replaced, `\lx@titlesec@claimed@<sec>`, does not count, nor does that record or
  // the binding with tokens added, as `\preto`/`\g@addto@macro` leave it: state.rs `extended_refused_definition`)
  let extends = |held: Option<Stored>| match held {
    Some(Stored::Expandable(c)) => {
      Rc::ptr_eq(&c, &now)
        || matches!(c.get_expansion(), Some(ExpansionBody::Tokens(held))
          if !held.is_empty() && body.len() > held.unlist_ref().len()
            && body.windows(held.unlist_ref().len()).any(|w| w == held.unlist_ref()))
    },
    _ => false,
  };
  extends(lookup_meaning(&T_CS!(s!("\\lx@titlesec@claimed@{sec}"))))
    || extends(lookup_meaning(&T_CS!(s!("\\{sec}"))))
    || !body.contains(&T_CS!("\\@startsection"))
}

#[rustfmt::skip]
LoadDefinitions!({
  let titlesec_opts = do_expand(Tokenize!(r"\csname opt@titlesec.sty\endcsname"))
    .map(|t| t.to_string())
    .unwrap_or_default();
  let has_option = |name: &str| titlesec_opts.split(',').any(|o| o.trim() == name);
  // titlesec's load makes the standard sectioning commands its own (titlesec.sty:1640-1677), whatever defined them
  // before, a class's wrapper too (mn2e.cls:609, 1903.10110; mnras.cls, 2606.20355, 2111.00583), but under `loadonly`
  // (:1195, :1521); a later `\@startsection` definition takes them back (`titlesec_holds`).
  let loadonly = has_option("loadonly");
  for sec in TITLESEC_CLASSED {
    assign_value(&s!("titlesec_released@{sec}"), false, Some(Scope::Global));
    if !loadonly && let Some(kernels) = lookup_meaning(&T_CS!(s!("\\lx@kernel@{sec}"))) {
      assign_meaning(&T_CS!(s!("\\{sec}")), kernels, Some(Scope::Global));
    }
    if let Some(dropped) = lookup_meaning(&T_CS!(s!("\\lx@dropped@{sec}"))) {
      assign_meaning(&T_CS!(s!("\\lx@titlesec@claimed@{sec}")), dropped, Some(Scope::Global));
    }
  }
  // `\lx@titlesec@ifholds{<sec>}{<titlesec's>}{<LaTeX's>}`: the part of a heading titlesec formats, while it holds
  // the command (`titlesec_holds`).
  DefMacro!("\\lx@titlesec@ifholds{}{}{}", sub[(sec, held, released)] {
    Ok(if titlesec_holds(&sec.to_string()) { held } else { released })
  });
  // Perl: titlesec.sty.ltxml — stubbed since no styling was implemented,
  // but the star + non-star forms actually DO dynamic-macro work in Perl.
  // This cycle brings those to parity.

  def_macro_noop("\\titlelabel{}")?;
  // \titleformat: star and normal forms
  DefMacro!("\\titleformat", "\\@ifstar{\\lx@titleformat@star}{\\lx@titleformat}");

  // `\titleformat*{\cmd}{format}` replaces only the format (titlesec.sty:672-683), keeping the
  // label and shape. Perl (titlesec.sty.ltxml:30-34) redefines the whole composer as
  // `<format> #1`, dropping the number (witness 2605.21802, KPE #328). A `\titleformat` already
  // given keeps its composer and shape class; otherwise titlesec's own default for the command
  // applies (titlesec.sty:1541-1563 `\ttl@@extract`, run for `\section`…`\subparagraph` at
  // :1631-1635): `\titleformat\cmd[runin or hang]{format}{\@seccntformat{cmd}}{0pt}` — the
  // format then covers label and title, as titlesec sets them (:740-795). Other commands (a
  // `\chapter`) take the format as their title font.
  DefMacro!("\\lx@titleformat@star {}{}", sub[(cmd, format)] {
    let cs_str = cmd.to_string();
    let sec = cs_str.strip_prefix('\\').unwrap_or(&cs_str).to_string();
    // The record's second item is the new format, set after the heading's format below (which also writes it).
    let record = if ttl_format_si(&sec, &format)? {
      mouth::tokenize_internal(TeXString::assembled(s!(
        "\\expandafter\\let\\csname ttlf@{sec}\\endcsname\\lx@titlesec@star@ttlf"
      ))).unlist()
    } else {
      vec![]
    };
    // (titlesec stores a format for a command it no longer holds, which nothing reads)
    if !titlesec_holds(&sec) {
      return Ok(Tokens::new(record));
    }
    let extracted = matches!(
      sec.as_str(),
      "section" | "subsection" | "subsubsection" | "paragraph" | "subparagraph"
    );
    let mut tokens: Vec<Token> = Vec::new();
    if extracted && !lookup_bool(&s!("titlesec_formatted@{sec}")) {
      // titlesec picks runin by the sign of the class's `\@startsection` after-skip (:1552-1553):
      // negative for the standard classes' `\paragraph`/`\subparagraph`.
      let shape = if sec.ends_with("paragraph") { "runin" } else { "hang" };
      tokens.push(T_CS!("\\lx@titleformat"));
      tokens.push(T_BEGIN!());
      tokens.extend(cmd.unlist());
      tokens.push(T_END!());
      tokens.push(T_OTHER!("["));
      tokens.extend(Explode!(shape));
      tokens.push(T_OTHER!("]"));
      tokens.push(T_BEGIN!());
      tokens.extend(format.unlist());
      tokens.push(T_END!());
      tokens.extend([T_BEGIN!(), T_CS!("\\@seccntformat"), T_BEGIN!()]);
      tokens.extend(Explode!(sec.as_str()));
      tokens.extend([T_END!(), T_END!(), T_BEGIN!()]);
      tokens.extend(Explode!("0pt"));
      // The before-code is `\ttl@passexplicit` (:1556-1571): the title itself under `explicit`
      // (:297-298), else `\ttl@case` (:301) — `\@firstofone`, or `\MakeUppercase` under the
      // package's `uppercase` option (:1284-1285, :1614-1615), which this binding does not read.
      // (A `\titleformat*` under `explicit` stops pdflatex with "Missing \begin{document}"; the
      // title is kept here rather than lost.)
      tokens.extend([T_END!(), T_BEGIN!()]);
      if lookup_bool("titlesec_explicit") {
        tokens.extend([T_PARAM!(), T_OTHER!("1")]);
      }
      tokens.extend([T_END!(), T_OTHER!("["), T_OTHER!("]")]);
    } else {
      tokens.push(T_CS!("\\lx@titleformat@font"));
      tokens.push(T_BEGIN!());
      tokens.extend(Explode!(sec.as_str()));
      tokens.push(T_END!());
      tokens.push(T_BEGIN!());
      tokens.extend(format.unlist());
      tokens.push(T_END!());
    }
    tokens.extend(record);
    Ok(Tokens::new(tokens))
  });
  // The format alone, with the shape class a `\titleformat` recorded.
  DefPrimitive!("\\lx@titleformat@font {}{}", sub[(sec, format)] {
    let sec = sec.to_string();
    let mut font_body: Vec<Token> = Vec::new();
    let cls = lookup_string(&s!("titlesec_shape_class@{sec}"));
    if !cls.is_empty() {
      font_body.push(T_CS!("\\lx@add@cssclass"));
      font_body.push(T_OTHER!(&cls));
    }
    font_body.extend(format.unlist());
    def_macro(T_CS!(&s!("\\format@title@font@{sec}")), None, held_by_titlesec(&sec, font_body, vec![]), None)?;
  });

  // Perl L42-57: \titleformat{cmd}[shape]{format}{label}{sep}{before}[after]
  // Perl ignores before/after. If shape maps to a CSS class, inject
  // `\@ADDCLASS{<class>}` after the format tokens. Then defines two
  // macros:
  //   \format@title@font@<sec>        := <format> [\@ADDCLASS <class>]
  //   \format@title@<sec>   ( 1 arg ) := <format> {<label>} \hspace{<sep>} <before>{#1}
  //                                      (a display/frame label on a line of its own; below)
  // The arguments are a macro's, as titlesec.sty:685-699 `\ttl@format@i`/`\ttl@format@ii` read them (a `}` for the
  // command, `{\titleformat}`, is tex.web §395's extra `}`: row R READARG395; 1910.11159, 2005.02481).
  DefMacro!("\\lx@titleformat {} [] {}{}{}{}[]", sub[(cmd, shape, format, label, sep, before, after)] {
    let mut tokens = vec![T_CS!("\\lx@titleformat@define")];
    for arg in [Some(cmd), shape, Some(format), Some(label), Some(sep), Some(before), after] {
      tokens.push(T_BEGIN!());
      tokens.extend(arg.map(Tokens::unlist).unwrap_or_default());
      tokens.push(T_END!());
    }
    Ok(Tokens::new(tokens))
  });
  DefPrimitive!("\\lx@titleformat@define {}{}{}{}{}{}{}",
    sub[(cmd, shape, format, label, sep, before, after)] {
    // The keyed name, `name=\cmd`, `numberless` (titlesec.sty:1425-1471 `\ttl@getkeys`; manual titlesec.tex:795-851):
    // `numberless` stores the numberless variant `\ttlf@<sec>/*`, its label and separator kept (titlesec.tex:849-850);
    // wiley-article.cls:247-256 (1911.06213, 2001.11582), 2112.09709. In key order (:1446-1456): the last `name` wins,
    // `numberless` (`\csname @tempswa<v>\endcsname`, default `true`; other values keep the switch) appends `/*`,
    // `page=v` puts `/v` first. The ambient switch is taken as false.
    let cs_str = cmd.to_string();
    let (mut named, mut suffix, mut swa) = (cs_str.clone(), String::new(), false);
    for (k, v) in split_keyval_items(&cs_str) {
      let v = v.map(|v| v.trim().to_string()); // keyval strips spaces again inside a stripped brace pair (`page={ odd }`)
      match (k.as_str(), v.as_deref()) {
        ("name", Some(v)) => named = v.to_string(),
        ("numberless", None | Some("true" | "false")) => swa = v.as_deref() != Some("false"),
        ("page", Some(v)) => suffix.insert_str(0, &s!("/{v}")),
        _ => {},
      }
      suffix.push_str(if k == "numberless" && swa { "/*" } else { "" });
    }
    let named = named.trim();
    let sec = named.strip_prefix('\\').unwrap_or(named);
    // The record, kept whatever reads it (titlesec.sty:713-723); a parameter reference outside `explicit` is the error
    // below, after which the title is the author's `#1`.
    let takes_title = lookup_bool("titlesec_explicit")
      || [&format, &label, &sep, &before, &after].iter().any(|part| has_parameter_reference(part.unlist_ref()));
    let items: [&[Token]; 5] =
      [format.unlist_ref(), label.unlist_ref(), sep.unlist_ref(), before.unlist_ref(), after.unlist_ref()];
    define_ttlf(&s!("{sec}{suffix}"), shape.to_string().trim(), items, takes_title)?;
    // Only "", `/*`, `/odd` and `/odd/*` are looked up (`\ttl@trylist` :1462-1471); a page has no parity in HTML and
    // one-sided titlesec fetches only `/odd` (`\ttlp@fetch`, :1497): any other suffix is never used.
    let numberless_key = match suffix.strip_prefix("/odd").unwrap_or(&suffix) {
      "" => false,
      "/*" => true,
      _ => return Ok(vec![]),
    };
    // (titlesec stores a format for a command it no longer holds, which nothing reads)
    if !titlesec_holds(sec) {
      return Ok(vec![]);
    }
    let shape = (!shape.is_empty()).then_some(shape);
    let after = Some(after);
    let shape_str = shape.as_ref().map(|s| s.to_string()).unwrap_or_default();
    let class = titlesec_shape_class(&shape_str);
    let (format, label, before) = (format.unlist(), label.unlist(), before.unlist());
    let after = after.map(|a| a.unlist()).unwrap_or_default();
    let mut explicit = lookup_bool("titlesec_explicit");
    if !explicit && [&label, &before, &after].iter().any(|part| has_parameter_reference(part)) {
      Error!(
        "misdefined",
        &s!("\\ttlf@{sec}"),
        &s!(
          "Illegal parameter number in definition of \\ttlf@{sec}: a title format's #1 needs \
           titlesec's `explicit` option"
        )
      );
      explicit = true;
    }

    // \format@title@font@<sec>
    let font_target = s!("\\format@title@font@{sec}{}", if numberless_key { "/*" } else { "" });
    // The shape's class goes first: a format may end in a macro that takes the title's next
    // token (`{\bfseries\MakeUppercase}`), which would otherwise take `\lx@add@cssclass`.
    let mut font_body: Vec<Token> = Vec::new();
    if let Some(cls) = class {
      font_body.push(T_CS!("\\lx@add@cssclass"));
      font_body.push(T_OTHER!(cls));
    }
    font_body.extend(format.iter().copied());
    // A later `\titleformat*` keeps this shape (and a shape without a class clears an earlier one); it changes the
    // numbered format only (titlesec.sty:676-683 `\ttlf@<sec>`).
    if !numberless_key {
      assign_value(&s!("titlesec_shape_class@{sec}"), class.unwrap_or("").to_string(), None);
      assign_value(&s!("titlesec_formatted@{sec}"), true, None);
    }
    def_macro(T_CS!(&font_target), None, held_by_titlesec(sec, font_body.clone(), vec![]), None)?;

    // \format@title@<sec>   (1 arg body)
    let body_target = s!("\\format@title@{sec}");
    let mut body: Vec<Token> = Vec::new();
    // titlesec.sty:420 (`\ttl@straight@i`): `\gdef\thetitle{\csname the#1\endcsname}`
    // when a title is typeset, so a label like mla.cls:196 `\thetitle.` works.
    body.extend(mouth::tokenize_internal(TeXString::assembled(s!(
      "\\gdef\\thetitle{{\\csname the{sec}\\endcsname}}"
    ))).unlist());
    // titlesec.sty:272-275: a heading met while a title is set is an Error, and none is begun.
    body.extend([T_CS!("\\let"), T_CS!("\\@startsection"), T_CS!("\\lx@titlesec@nested"),
      T_CS!("\\let"), T_CS!("\\lx@startsection"), T_CS!("\\lx@titlesec@nested")]);
    // titlesec runs `<format>` once, before the label, setting label and title inside it
    // (titlesec.sty:740-795 `\ttlh@display`/`\ttlh@hang`/`\ttlh@runin`, :797-818 `\ttlhx@block`);
    // the kernel's `\lx@format@title@@` applies `\format@title@font@<sec>` to the title again
    // (base_utilities.rs, Perl Base_Utility.pool.ltxml:1099-1101) — visible material printed twice
    // ("XX1 XXIntro"), an alignment in the format dropped from numbered titles (KPE #327). Run it
    // from a copy and empty the font macro for the rest of this title's group; the copy keeps a
    // format ending in an argument-taking macro (`{\bfseries\MakeUppercase}`) off the `\let`.
    // Under `explicit` a format naming the title (`\edef\mytitle{#1}`) is `\ttlf@<sec>#1`'s (:715-718): set in place.
    let in_place = explicit && has_parameter_reference(&format);
    if !in_place {
      body.extend([T_CS!("\\let"), T_CS!("\\lx@titlesec@format"), T_CS!(&font_target)]);
    }
    body.extend([T_CS!("\\let"), T_CS!(&font_target), T_CS!("\\@empty")]);
    if in_place { body.extend(font_body) } else { body.push(T_CS!("\\lx@titlesec@format")) }
    // The `hang` (default) and `runin` shapes hand the format label, separator and title as one
    // group (titlesec.sty:767 `#1{…}`, :788), so a format ending in `\MakeUppercase` takes them
    // all; `display` and `block` set them after it (:748, :806).
    let grouped = matches!(shape_str.as_str(), "" | "hang" | "runin");
    if grouped {
      body.push(T_BEGIN!());
    } else {
      // …with `\ttl@glcmds` or `\ifhmode` between (:748, :806, :872), which a format's last macro takes, not the label
      // or the before-code's `\fontsize` ("1416Appendix": 2407.07008, 2412.15218).
      body.push(T_CS!("\\lx@empty"));
    }
    // Every shape sets the label in a group of its own (titlesec.sty:752 `{#2\ttl@strut\@@par}`,
    // :773 `\sbox\z@{#2…}`, :791 `{\ttl@strut#2}`, :810 `{#2}`, :837 `\hbox{#2}`, :879, :953,
    // :1003), so a font the label sets stays in it; `display` and `frame` set it on a line of its
    // own above the title (:752, the separator a `\vspace`; :837-846), the others
    // `\hspace{sep}` before the title. Ungrouped, a display label's `\Large` sized the title and
    // ran into it ("Chapter 1Introducción", unamth-template tesis). `hang` sets the separator in the label's group
    // (:773), so a label that is a macro reads it there (`\titlespacing`, a format short of arguments; 2501.04703).
    // Its strut, there and in `display`, `leftmargin` and `rightmargin` (:752, :879, :916), is what a label's last macro
    // takes (`\thesection\periodafter`: 2010.00258, 2607.05398); in the other shapes the `}` follows, TeX's error.
    let label_at = body.len();
    if matches!(shape_str.as_str(), "display" | "frame") {
      body.extend([T_CS!("\\lx@titleline"), T_BEGIN!(), T_BEGIN!()]);
      body.extend(label.iter().copied());
      if shape_str == "display" {
        body.extend([T_CS!("\\ttl@strut"), T_CS!("\\lx@empty")]); // (`\@@par`)
      }
      body.extend([T_END!(), T_END!()]);
    } else {
      let hang = matches!(shape_str.as_str(), "" | "hang");
      body.push(T_BEGIN!());
      body.extend(label.iter().copied());
      if hang || matches!(shape_str.as_str(), "leftmargin" | "margin" | "rightmargin") {
        body.push(T_CS!("\\ttl@strut"));
      }
      if !hang {
        body.push(T_END!());
      }
      body.extend([T_CS!("\\ttl@calc"), T_CS!("\\hspace"), T_BEGIN!()]);
      body.extend(sep.unlist());
      body.push(T_END!());
      if hang {
        body.push(T_END!());
      }
    }
    let label_end = body.len();
    // The before-code takes the title as its argument, `#4{#8}` (:754, :777, :792, :814, :857,
    // :880, :954, :1004); under the `explicit` option the title is the before-code's own `#1` and
    // `#8` is empty (:296-299, :714-719). Perl ignores the before-code (titlesec.sty.ltxml:42-57),
    // dropping an explicit title's `#1.` period or `\MakeUppercase{#1}` (KNOWN_PERL_ERRORS #332).
    // Without `explicit`, a parameter reference there (or in the label or after-code, which go into
    // the same `\ttlf@<sec>`) is TeX's "Illegal parameter number in definition of \ttlf@<sec>";
    // the title is then the author's `#1` (as when a class loaded titlesec before the document
    // asked for `explicit`), not printed a second time after it (see `explicit` above).
    body.extend(before);
    body.push(T_BEGIN!());
    if !explicit {
      body.push(T_PARAM!());
      body.push(T_OTHER!("1"));
    }
    body.push(T_END!());
    // `\kern\z@` follows (:755, :778, :815, :857, :880), which a before-code of two arguments takes; in `runin` the
    // after-code and `\unskip` do.
    if shape_str != "runin" {
      body.push(T_CS!("\\lx@empty"));
    }
    // The after-code runs in the heading's group after the title (display :756, hang :780, block
    // :816, frame :862, leftmargin :897 at the next paragraph's start): a `\setcounter{equation}{0}`
    // resets, an `\endlist` closes the list its before-code opened (AVT.sty's `\part`, 2605.05095);
    // a rule after a display title sits at the title's end. `rightmargin`, `wrap` and `drop` never
    // use it (:901-1029). A run-in title ends `#4{#8}#5\unskip` (:792), after-code or none.
    // `\@@par` ends it in `hang`, `display`, `block` and `frame` (:756, :780, :816, :862), as a heading's title (OD #1219).
    if !matches!(shape_str.as_str(), "rightmargin" | "wrap" | "drop") {
      let ends_in_par = !after.is_empty()
        && matches!(shape_str.as_str(), "" | "hang" | "display" | "block" | "frame");
      body.extend(after);
      if ends_in_par {
        body.extend([T_CS!("\\lx@empty"), T_CS!("\\unskip")]);
      }
    }
    if shape_str == "runin" {
      body.extend([T_CS!("\\unskip"), T_CS!("\\lx@empty")]); // (`\sbox`'s `\color@endgroup`, latex.ltx:16143)
    }
    if grouped {
      body.push(T_END!());
    }
    // A numberless title (starred, or past `secnumdepth`: `\ttl@labelling`, :368-381) is the same, without the label
    // (`\ifttl@label`, :751, :771, :791, :809, :916, :953, :1003; manual titlesec.tex:345-347; 1905.13490, 2208.03566).
    // A numberless variant, once given, is used rather than the numbered format (`\ttl@trylist`, :69, :1462-1471).
    let mut numberless = body.clone();
    if !numberless_key {
      numberless.drain(label_at..label_end);
    }
    let released = mouth::tokenize_internal(TeXString::assembled(s!("\\lx@format@title@font@@{{{sec}}}{{#1}}")));
    if numberless_key || !lookup_bool(&s!("titlesec_numberless@{sec}")) {
      def_macro(T_CS!(s!("\\format@title@numberless@{sec}")), convert_latex_args(1, None)?,
        held_by_titlesec(sec, numberless, released.unlist()), None)?;
    }
    if numberless_key {
      assign_value(&s!("titlesec_numberless@{sec}"), true, None);
      return Ok(vec![]);
    }
    // The before-code takes the author's title, as titlesec's `#4{#8}` does, not the kernel's
    // `{\lx@format@title@font@@{<sec>}…}` (`\lx@titlesec@title`).
    let inner_target = s!("\\format@title@@{sec}");
    def_macro(T_CS!(&inner_target), convert_latex_args(1, None)?, Tokens::new(body), None)?;
    // A command titlesec no longer holds is LaTeX's heading, composed as the kernel composes it (`\lx@@format@title@@`).
    let latex_title = mouth::tokenize_internal(TeXString::assembled(s!(
      "\\lx@@compose@title{{\\lx@fnum@@{{{sec}}}}}{{#1}}"
    ))).unlist();
    let titlesec_title =
      vec![T_CS!("\\lx@titlesec@title"), T_CS!(&inner_target), T_BEGIN!(), T_PARAM!(), T_OTHER!("1"), T_END!()];
    def_macro(T_CS!(&body_target), convert_latex_args(1, None)?,
      held_by_titlesec(sec, titlesec_title, latex_title),
      None)?;
  });
  // `\lx@titlesec@title <body>{<title>}`: `<body>{<title>}` without the kernel's leading
  // `\lx@format@title@font@@{<sec>}` (`\lx@format@title@@`, tags_refnums.rs), which the body empties anyway (above).
  // Handed to the before-code, mfirstuc's `\capitalisefmtwords` read that wrapper as a text command and
  // recursed until the stack overflowed (ccjnl.cls, witnesses 2208.03460, 2208.09785, 2209.08255).
  DefMacro!("\\lx@titlesec@title Token {}", sub[(body, title)] {
    let mut tokens = title.clone().strip_braces().unlist();
    let lead = tokens.iter().take_while(|t| t.get_catcode() == Catcode::SPACE).count();
    let wrapped = tokens.get(lead) == Some(&T_CS!("\\lx@format@title@font@@"))
      && tokens.get(lead + 1).is_some_and(|t| t.get_catcode() == Catcode::BEGIN);
    let mut depth = 0usize;
    let close = tokens.iter().skip(lead + 1).position(|t| {
      match t.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth = depth.saturating_sub(1),
        _ => {},
      }
      depth == 0
    });
    let mut out = vec![body, T_BEGIN!()];
    match close {
      Some(close) if wrapped => {
        tokens.drain(lead..lead + 2 + close);
        out.extend(tokens);
      },
      _ => out.extend(title.unlist()),
    }
    // titlesec's `#4{#8}` has no token after the title: the kernel's stand-in for latex.ltx's `\@@par` (sect04.rs
    // `\lx@empty\unskip`, last before the title's closing braces) goes (mfirstuc's `\capitalisefmtwords` read it as
    // words). By identity: a user's `\@empty` in the title stays (`\ifx\x\@empty`).
    if let Some(at) = out.iter().rposition(|t| t.get_catcode() != Catcode::END)
      && at > 0
      && out[at - 1..=at] == [T_CS!("\\lx@empty"), T_CS!("\\unskip")]
    {
      out.drain(at - 1..=at);
    }
    out.push(T_END!());
    Ok(Tokens::new(out))
  });

  DefMacro!("\\chaptertitlename",                        "\\chaptername");
  def_macro_noop("\\titlespacing OptionalMatch:* {}{}{}{}[]")?;
  // titlesec stores each title's spacing in `\ttls@<section>` =
  // `{left}{right}{before}{after}{afterindent}` (titlesec.sty:640-658) and
  // fills it at load for the five standard sectioning commands
  // (`\ttl@extract`, :1579-1628). Ours are not built on `\@startsection`, so
  // titlesec's own fallback for such a command applies (:1587-1590
  // `\titlespacing*#1{\z@}{*3}{*2}`). The spacing is not rendered, but ctex
  // reads the record at the end of titlesec's load: ctex-heading-article.def:
  // 490-528 `\__ctex_titlesec_spacing:nnnnnn` takes its five groups plus the
  // name, and on an undefined record ran away across the headings map into a
  // `\csname CTEX@…` (mynsfc, qyxf-book, bjfuthesis; TeX Live class census
  // 2026-09-24; Perl's binding lacks the record too). ctex-heading-book.def:669
  // also resets `\ttl@chapterout` (titlesec.sty:402).
  for name in ["section", "subsection", "subsubsection", "paragraph", "subparagraph"] {
    def_macro(T_CS!(s!("\\ttls@{name}")), None,
      TokenizeInternal!(r"{\z@}{\z@}{*3}{*2}{\z@}"), None)?;
  }
  DefMacro!("\\ttl@chapterout", "\\typeout{\\chaptertitlename\\space\\thechapter.}");
  // The title's case (:1614-1615) and the before-code a format passes the title to, as `\ttl@select` sets it without
  // `explicit` (:301): a paper's titlesec copy under another name gives its formats that before-code
  // (titlesecMod.sty:1464, 1501.02633, 1505.02642; mytitlesec.sty, 1801.07174, 2007.08085; titlesecfix.sty, 2002.06448).
  Let!("\\ttl@case", "\\@firstofone");
  Let!("\\ttl@passexplicit", "\\ttl@case");
  // :1172 `\ttl@strut` as `nostruts` has it, a strut being no text; :204 `\ttl@calc`, `\hspace` or `\vspace` by a length.
  def_macro_noop("\\ttl@strut")?;
  DefMacro!("\\ttl@calc{}{}", "#1{#2}");
  // :746, :1172: `\nostruts` leaves out the struts, which set nothing here. A stub, as TeX has it in a heading only: a
  // document's `\newcommand` of it, before or after the load, stands (2404.13450, 2407.17528).
  if !is_defined("\\nostruts") {
    with_origin(DefinitionOrigin::Stub, || def_macro_noop("\\nostruts"))?;
  }
  // :244-245, and what stands in for `\@startsection` in a title: the heading's title stays as text.
  DefMacro!("\\ttl@nest@error", "\\PackageError{titlesec}{Nested titles}{Titles must not be nested}");
  DefMacro!("\\lx@titlesec@nested{}{}{}{}{}{} OptionalMatch:* []", "\\ttl@nest@error");

  DefMacro!("\\filright",  "\\raggedright");
  DefMacro!("\\filcenter", "\\centering");
  DefMacro!("\\filleft",   "\\raggedleft");
  def_macro_noop("\\fillast")?;
  DefMacro!("\\filinner",  "\\filleft");
  DefMacro!("\\filouter",  "\\filright");
  // titlesec.sty:1164-1165: an interword glue, the font's space, stretch and shrink; Perl's
  // `DefRegister('\wordsep', Dimension(0))` (titlesec.sty.ltxml:68) set a run-in title flush
  // against its number (KPE #317).
  DefMacro!("\\wordsep", "\\fontdimen\\tw@\\font \\@plus \\fontdimen\\thr@@\\font \\@minus \\fontdimen4\\font");
  // titlesec.sty:1039-1041 `\newdimen\titlewidth`, `\titlewidthlast`,
  // `\titlewidthfirst` — set by the `calcwidth` machinery and read in user
  // title formats (titlesec.tex:1780 `\addtolength{\titlewidth}{2pc}`).
  // Guard: `perfect_kernel_batch54::titlesec_title_width_registers_exist`.
  DefRegister!("\\titlewidth", Dimension(0));
  DefRegister!("\\titlewidthlast", Dimension(0));
  DefRegister!("\\titlewidthfirst", Dimension(0));
  // titlesec.sty:174-177: the units of a `*n` in `\titlespacing`, skips a document sets.
  // Witness: 2009.10088 (`=10pt` stood in the text).
  raw_tex(
    r"\newskip\beforetitleunit \beforetitleunit=1ex plus.3ex minus.06ex \newskip\aftertitleunit \aftertitleunit=1ex plus.1ex\relax",
  )?;

  // titlesec.sty:1088-1095 `\titleline*[align]{material}` (the star, then `[s]`); Perl's
  // `[]{}` (titlesec.sty.ltxml:70) took the star as the material and left `[c]` in the title
  // (the titlesec manual's own example, titlesec.tex:1779-1793; KPE #317). The material is a line
  // of its own in the title (titlesec.sty:1095-1109): the material, then a line break — none when
  // it sets nothing (rule-only `{\titlerule*…}`, the rules being layout). The inner group scopes
  // a `\small` in it (a constructor's argument is not a group); `[align]` is layout.
  DefMacro!("\\titleline OptionalMatch:* []{}", "\\lx@titleline{{#3}}");
  DefConstructor!("\\lx@titleline{}", "#1?#1(<ltx:break/>)()");
  DefMacro!("\\titlerule", "\\@ifstar{\\lx@titlerule@star}{\\lx@titlerule}");
  def_macro_noop("\\lx@titlerule@star []{}")?;
  def_macro_noop("\\lx@titlerule []")?;

  // titlesec.sty:1047 `\let\iftitlemeasuring\@secondoftwo`: a two-branch choice, the first only
  // while titlesec measures a title, which LaTeXML never does. Perl's `DefConditional`
  // (titlesec.sty.ltxml:75) skipped both branches and the title to a missing `\fi` (KPE #317).
  Let!("\\iftitlemeasuring", "\\@secondoftwo");
  def_macro_noop("\\assignpagestyle{}{}")?;
  def_macro_noop("\\sectionbreak")?;
  def_macro_noop("\\subsectionbreak")?;
  def_macro_noop("\\subsubsectionbreak")?;
  def_macro_noop("\\paragraphbreak")?;
  def_macro_noop("\\subparagraphbreak")?;

  // titlesec.sty:112-165 `\titleclass{\cmd}[level]{class}[parent]`: for a NEW
  // command the class layer `\edef`s it (:138-139) and records its level in
  // `\ttll@<name>` (:122, or parent's +1 through `\ttl@class@iv`). The
  // former no-op left regulatory.sty:116/121 `\titleclass{\article}[0]
  // {straight}` / `\titleclass{\para}{straight}[\article]` undefined
  // (regulatory example1/2 -en/-nl; Perl titlesec.sty.ltxml:83 shares the
  // no-op). A kernel sectioning command (locked) keeps its binding; a new
  // one becomes an `\@startsection` heading at the titlesec level, shifted
  // by one in a chapterless class (LaTeX's own level 0 is `\chapter`; titlesec.sty:1526 `\@ifundefined{chapter}`,
  // `state::class_defines_chapter`, not a `chapter` counter alone). Guard:
  // `perfect_kernel_batch54::titleclass_defines_a_new_heading_command`.
  DefPrimitive!("\\titleclass {} [] {} []", sub[(cmd, level, _class, parent)] {
    let Some(cmd) = cmd.unlist().into_iter().find(|t| t.get_catcode() == Catcode::CS) else {
      return Ok(vec![]);
    };
    let name = cmd.with_str(|s| s.trim_start_matches('\\').to_string());
    let ttll: i64 = if let Some(level) = level.as_ref() {
      level.to_string().trim().parse().unwrap_or(0)
    } else if let Some(parent) = parent.as_ref() {
      let pname = parent.to_string();
      let pname = pname.trim().trim_start_matches('\\');
      do_expand(Tokenize!(TeXString::assembled(s!("\\csname ttll@{pname}\\endcsname"))))
        .map(|t| t.to_string().trim().parse::<i64>().unwrap_or(0) + 1)
        .unwrap_or(1)
    } else {
      // an existing level's class change: nothing to (re)define here
      return Ok(vec![]);
    };
    def_macro(T_CS!(s!("\\ttll@{name}")), None, Tokens::new(ExplodeText!(s!("{ttll}"))), None)?;
    if lookup_meaning(&cmd).is_some() {
      return Ok(vec![]); // \section & co keep their (locked) bindings
    }
    let shift = if has_chapter_counter() && class_defines_chapter() { 0 } else { 1 };
    def_macro(
      cmd,
      None,
      mouth::tokenize_internal(TeXString::assembled(
        s!("\\lx@startsection{{{name}}}{{{}}}{{}}{{}}{{}}{{}}", ttll + shift))),
      None,
    )?;
  });

  // titlesec.sty:103-106 the class layer a heading command runs: `\section` is
  // `\ttl@straightclass{section}`, which reads the star, `[<toc>]` and title (`\ttl@useclass`,
  // :97-101) and sets the heading at the command's level. Classes and packages call it to set a
  // heading under the current format: the `\gdef\section{…{\ttl@straightclass{section}}}` that
  // forbids a starred `\section` after `\maketitle` and the `\ttl@straightclass{subsection}*{…}`
  // of an end-of-document report (an arXiv-shipped class; run 340: 9 first errors, witnesses
  // 2411.16470, 2110.09815, 2405.10751). Ours are the kernel `\@startsection` at the command's
  // level — the kernel one for the standard commands, else the `\titleclass` level, shifted as
  // `\titleclass` shifts it.
  DefMacro!("\\ttl@straightclass{}", sub[(name)] { Ok(ttl_class_heading(&name.to_string())) });
  Let!("\\ttl@partclass", "\\ttl@straightclass");
  Let!("\\ttl@topclass", "\\ttl@straightclass");
  Let!("\\ttl@pageclass", "\\ttl@straightclass");

  // titlesec.sty:1384-1414: without the `pagestyles` option, the first `\newpagestyle`,
  // `\renewpagestyle` or `\widenhead` inputs titleps.sty and runs again (`\providecommand`, so a
  // titleps already loaded keeps its own). Run 340: 94 first errors (witnesses 2103.06559,
  // 2103.11758, 1309.0832).
  RawTeX!(r"\providecommand\newpagestyle{\input{titleps.sty}\newpagestyle}
\providecommand\renewpagestyle{\input{titleps.sty}\renewpagestyle}
\providecommand\widenhead{\input{titleps.sty}\widenhead}");

  // titlesec.sty L1178 + L1385-1422: the `pagestyles` option (also the
  // deprecated `psfloats`/`pagegrids` aliases) makes titlesec
  // `\input{titleps.sty}` at the end of its load. Mirror that with the
  // titleps binding. Witness: ufrgscca-abnt.sty L133
  // `\RequirePackage[pagestyles,clearempty]{titlesec}` (perfect-kernel).
  if titlesec_opts.contains("pagestyles") || titlesec_opts.contains("pagegrids") {
    RequirePackage!("titleps");
  }
  // titlesec.sty:1208 `\DeclareOption{explicit}{\ttl@explicittrue}`: the title is `#1` inside a
  // format's before-code (read by `\lx@titleformat`).
  if has_option("explicit") {
    assign_value("titlesec_explicit", true, Some(Scope::Global));
  }
  // :1222-1228, :1356: the room a title needs at the foot of a page, a macro a document redefines.
  if has_option("nobottomtitles") || has_option("nobottomtitles*") {
    DefMacro!("\\bottomtitlespace", ".2\\textheight");
  } else {
    DefMacro!("\\bottomtitlespace", "-1\\p@");
  }
  // The shapes (titlesec.sty:740-1029) set a title from eight items; here a `\ttlf@<sec>` record names one only as data,
  // the heading being the binding's `\format@title@<sec>`.
  RawTeX!(r"\def\ttlh@display#1#2#3#4#5#6#7#8{}
\def\ttlh@hang#1#2#3#4#5#6#7#8{}
\def\ttlh@runin#1#2#3#4#5#6#7#8{}
\gdef\ttlhx@block#1#2#3#4#5#6#7#8{}
\gdef\ttlhx@frame#1#2#3#4#5#6#7#8{}
\gdef\ttlhx@leftmargin#1#2#3#4#5#6#7#8{}
\let\ttlhx@margin\ttlhx@leftmargin
\gdef\ttlhx@rightmargin#1#2#3#4#5#6#7#8{}
\gdef\ttlhx@wrap#1#2#3#4#5#6#7#8{}
\gdef\ttlhx@drop#1#2#3#4#5#6#7#8{}");
  // titlesec's load records each standard command's format from its `\@startsection` call (`\ttl@extract`,
  // :1541-1572, :1631-1635): `\titleformat\cmd[runin if the after-skip is negative]{<style>}{\@seccntformat{<name>}}
  // {\z@}\ttl@passexplicit`, without setting the heading (`titlesec_formatted@<sec>` stays unset). The call is the
  // definition titlesec replaced, else the command's own; the kernel's carries no style or skips (revtex4-2.cls:6628-6670
  // differs from article.cls:302-321), so its record has an empty style and is run-in for a `\paragraph`, as both are.
  let takes_title = lookup_bool("titlesec_explicit");
  for sec in TITLESEC_CLASSED {
    let call = |cs: String| match lookup_meaning(&T_CS!(cs)) {
      Some(Stored::Expandable(def)) => match def.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => {
          let body = body.unlist_ref();
          body.iter().position(|t| *t == T_CS!("\\@startsection"))
            .and_then(|at| undelimited_args(&body[at + 1..], 6)).map(|(args, _)| args)
        },
        _ => None,
      },
      _ => None,
    };
    let args = call(s!("\\lx@dropped@{sec}")).or_else(|| call(s!("\\{sec}")))
      .unwrap_or_else(|| vec![ExplodeText!(sec), vec![], vec![], vec![], vec![], vec![]]);
    let runin = match args[4].iter().find(|t| t.get_catcode() != Catcode::SPACE) {
      Some(first) => *first == T_OTHER!("-"),
      None => sec.ends_with("paragraph"),
    };
    let mut label = vec![T_CS!("\\@seccntformat"), T_BEGIN!()];
    label.extend_from_slice(&args[0]);
    label.push(T_END!());
    let items: [&[Token]; 5] = [&args[5], &label, &[T_CS!("\\z@")], &[T_CS!("\\ttl@passexplicit")], &[]];
    define_ttlf(sec, if runin { "runin" } else { "hang" }, items, takes_title)?;
  }
});

/// The heading `\ttl@straightclass{<name>}` sets: the kernel `\@startsection{<name>}{<level>}…` (under its own name
/// `\lx@startsection`, which a raw class that re-lets `\@startsection` does not reach; sect04.rs) (which
/// reads the star, `[<toc>]` and title), at the kernel level of a standard sectioning command, else at
/// the `\ttll@<name>` level `\titleclass` recorded, shifted by one in a chapterless class as
/// `\titleclass` defines the command (titlesec's own level 0 is `\part` there, LaTeX's `\chapter`).
fn ttl_class_heading(name: &str) -> Tokens {
  let name = name.trim().trim_start_matches('\\');
  let level = match name {
    "part" => Some(-1),
    "chapter" => Some(0),
    "section" => Some(1),
    "subsection" => Some(2),
    "subsubsection" => Some(3),
    "paragraph" => Some(4),
    "subparagraph" => Some(5),
    _ => None,
  };
  let level = level.unwrap_or_else(|| {
    let shift = if has_chapter_counter() && class_defines_chapter() {
      0
    } else {
      1
    };
    do_expand(Tokenize!(TeXString::assembled(s!(
      "\\csname ttll@{name}\\endcsname"
    ))))
    .map(|t| t.to_string().trim().parse::<i64>().unwrap_or(0))
    .unwrap_or(0)
      + shift
  });
  mouth::tokenize_internal(TeXString::assembled(s!(
    "\\lx@startsection{{{name}}}{{{level}}}{{}}{{}}{{}}{{}}"
  )))
}
