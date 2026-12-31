use latexml_core::parameter::read_braced;
use latexml_engine::tex_tables::{add_row_skip, between_rows, set_next_rule_width};

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: booktabs.sty.ltxml
  // Adjust thickness of rules? Currently no support for variable thickness.
  // The widths and spaces are therefore read untyped: they are unused, and a
  // typed read hands what follows the value back to the input (OXIDIZED_DESIGN
  // #317), which between rows opens a cell — `\cmidrule[lr]{1-2}` for `(lr)`
  // put "lr" in the next row and lost the next rule (2605.27476, 2605.25272),
  // `\addlinespace[2pt plus 1pt]` put "plus 1pt" there (booktabs.sty:80-82 reads
  // a skip). Perl reads `[Dimension]` (booktabs.sty.ltxml) and drops the rest.

  // The width is still a <dimen> to TeX (booktabs.sty:85-114 `\@BTrule[#1]`
  // assigns it), so one that is not reports what Perl's `[Dimension]` read
  // reports — "Missing number (Dimension)" / "Illegal unit" Warnings
  // (Gullet.pm:969-972), at the rule — judged on its text (`width_shape`, the
  // shapes of tex.web §448-458) at expansion time, so nothing is left between the
  // rows (witnesses 2605.27476, 2605.25272: `\cmidrule[lr]`). pdflatex: the same as Errors. Under
  // tabularray (its `booktabs` library, `\toprule[2pt,red]`) the brackets hold
  // tabularray's keys, not a width.
  DefMacro!("\\lx@booktabs@width{}", sub[(width)] {
    if !width.is_empty() && !package_loaded("tabularray") {
      match width_shape(&width.to_string()) {
        WidthShape::Dimension => {},
        WidthShape::NoUnit => Warn!(
          "expected",
          "<unit>",
          "Illegal unit of measure (pt inserted).",
          s!("in the rule width [{width}]")
        ),
        WidthShape::NoNumber => Warn!(
          "expected",
          "<number>",
          "Missing number (Dimension), treated as zero.",
          s!("in the rule width [{width}]")
        ),
      }
    }
    Ok(Tokens!())
  });

  // The rules draw through the load-time `\hline` (`\ltx@saved@hline`, below), as `\cmidrule` does through
  // `\ltx@saved@cline`: real booktabs never calls `\hline` (booktabs.sty:62-72), so `\let\hline\midrule`
  // (2508.18788) must not loop (Perl booktabs.sty.ltxml:23-27 shares it).
  // \toprule[thickness]  doubled
  // (the spaces and widths they set in TeX, `\lx@booktabs@above` and `\lx@booktabs@below` below, are measured only)
  DefMacro!("\\toprule[]", "\\lx@booktabs@width{#1}\\lx@booktabs@above{1}{\\abovetopsep}{#1}{\\heavyrulewidth}\
    \\ltx@saved@hline\\lx@booktabs@second\\ltx@saved@hline\\lx@booktabs@below{1}{\\belowrulesep}");
  // \midrule[thickness]
  DefMacro!("\\midrule[]", "\\lx@booktabs@width{#1}\\lx@booktabs@above{1}{\\aboverulesep}{#1}{\\lightrulewidth}\
    \\ltx@saved@hline\\lx@booktabs@below{1}{\\belowrulesep}");
  // \bottomrule[thickness] doubled
  DefMacro!("\\bottomrule[]", "\\lx@booktabs@width{#1}\\lx@booktabs@above{1}{\\aboverulesep}{#1}{\\heavyrulewidth}\
    \\ltx@saved@hline\\lx@booktabs@second\\ltx@saved@hline\\lx@booktabs@below{1}{\\belowbottomsep}");

  // booktabs.sty:85-103 `\@BTrule` and :117 `\@BTendrule`: `{rule class}{space above}{width}{default width}` sets the
  // skip above a rule and its thickness, `{rule class}{space below}` the skip below it unless a rule of class 1 is next.
  DefMacro!("\\lx@booktabs@above{}{}{}{}", sub[(class, above, width, default)] {
    if between_measured_rows() {
      let class = class.to_string();
      let skip = match (class.as_str(), last_rule_class()) {
        ("2", _) | (_, 0) => booktabs_dimension(above)?,
        (_, 1) => booktabs_dimension(Tokens!(T_CS!("\\doublerulesep")))?,
        _ => Dimension::default(),
      };
      add_row_skip(skip);
      let width = booktabs_dimension(if width.is_empty() { default } else { width })?;
      set_next_rule_width(width);
    }
    Ok(Tokens!())
  });
  // (the second `\hline` of a heavy rule, Perl's mark for its weight, has no height of its own)
  DefMacro!("\\lx@booktabs@second", sub[_args] {
    if between_measured_rows() {
      set_next_rule_width(Dimension::default());
    }
    Ok(Tokens!())
  });
  DefMacro!("\\lx@booktabs@below{}{}", sub[(class, below)] {
    if between_measured_rows() {
      let next_is_rule = next_token_is(&["\\toprule", "\\midrule", "\\bottomrule", "\\cmidrule", "\\specialrule",
        "\\addlinespace"])?;
      let last = if !next_is_rule { 0 } else if class.to_string() == "1" { 1 } else { 2 };
      set_last_rule_class(last)?;
      if last != 1 {
        add_row_skip(booktabs_dimension(below)?);
      }
    }
    Ok(Tokens!())
  });
  // booktabs.sty:155-187 `\@@@cmidrule`, `\@xcmidrule`: rules in a row overprint, a `\morecmidrules` apart.
  DefMacro!("\\lx@booktabs@above@cmid", sub[_args] {
    if between_measured_rows() && last_rule_class() == 0 {
      add_row_skip(booktabs_dimension(Tokens!(T_CS!("\\aboverulesep")))?);
    }
    Ok(Tokens!())
  });
  DefMacro!("\\lx@booktabs@below@cmid{}", sub[(width)] {
    if between_measured_rows() {
      let width = booktabs_dimension(if width.is_empty() { Tokens!(T_CS!("\\cmidrulewidth")) } else { width })?;
      let last = if next_token_is(&["\\cmidrule"])? {
        1
      } else {
        add_row_skip(width);
        let more = next_token_is(&["\\morecmidrules"])?;
        add_row_skip(booktabs_dimension(Tokens!(T_CS!(if more { "\\cmidrulesep" } else { "\\belowrulesep" })))?);
        i64::from(more)
      };
      set_last_rule_class(last)?;
    }
    Ok(Tokens!())
  });

  // \cmidrule[thickness](trim){col-col}
  DefMacro!("\\@afterfi Until:\\fi", "\\fi#1");
  // Whether a width was given: `\detokenize`'s emptiness test, as `\ifx.#1.` is true for `[.5pt]`, whose leading `.`
  // it compares with its own, so "5pt." was typeset into the next cell (2405.01314; Perl booktabs.sty.ltxml:31-33).
  // booktabs.sty:136-139 peeks for `(` inside `\noalign{\ifnum0=`}\fi…`: no cell starts (`\lx@noalign@ifnextchar`).
  DefMacro!("\\cmidrule[]",
    r"\lx@booktabs@width{#1}\lx@noalign@ifnextchar({\if\relax\detokenize{#1}\relax\expandafter\ltx@@cmidrule\else\@afterfi\ltx@@cmidrule[#1]\fi}{\if\relax\detokenize{#1}\relax\expandafter\ltx@cmidrule\else\@afterfi\ltx@cmidrule[#1]\fi}"
  );
  // The cmidrule helpers draw the partial rule via `\cline`. They route through
  // a PRIVATE saved copy (`\ltx@saved@cline`, captured at load below) rather than
  // the public `\cline`, so a document `\let\cline\cmidrule` (a common idiom to
  // make `\cline` render like a booktabs rule) does NOT create a
  // `\cmidrule`→`\cline`→`\cmidrule` infinite expansion. Real LaTeX avoids the
  // cycle because its `\cmidrule` draws the rule directly; LaTeXML's simplified
  // `\cmidrule`→`\cline` binding (shared with Perl, which hangs on this — see
  // KNOWN_PERL_ERRORS) would otherwise loop until the conditional limit.
  // Witnesses: arXiv 2506.23179, 2511.17056 (both `\let\cline\cmidrule`).
  // Output-neutral for ordinary `\cmidrule` (saved CS == `\cline` at load).
  DefMacro!("\\ltx@@cmidrule[] SkipMatch:( Until:){}", "\\lx@booktabs@above@cmid\\ltx@saved@cline{#3}\\lx@booktabs@below@cmid{#1}");
  DefMacro!("\\ltx@cmidrule[]{}", "\\lx@booktabs@above@cmid\\ltx@saved@cline{#2}\\lx@booktabs@below@cmid{#1}");

  // add vspace
  DefMacro!("\\addlinespace[]",
    "\\if\\relax\\detokenize{#1}\\relax\\expandafter\\@firstoftwo\\else\\expandafter\\@secondoftwo\\fi\
     {\\lx@booktabs@below{2}{\\defaultaddspace}}{\\lx@booktabs@below{2}{#1}}");
  // adjust spacing to make double line
  def_macro_noop("\\morecmidrules")?;
  // \specialrule{thickness}{above}{below}
  DefMacro!("\\specialrule{}{}{}",
    "\\lx@booktabs@above{2}{#2}{#1}{}\\ltx@saved@hline\\lx@booktabs@below{2}{#3}");

  // Capture the real `\cline` and `\hline` at load time (before any document redefinition)
  // so `\cmidrule` can draw its rule without depending on the live `\cline`.
  TeX!(r"\let\ltx@saved@cline\cline \let\ltx@saved@hline\hline");

  TeX!(r"\newdimen\heavyrulewidth
\newdimen\lightrulewidth
\newdimen\cmidrulewidth
\newdimen\belowrulesep
\newdimen\belowbottomsep
\newdimen\aboverulesep
\newdimen\abovetopsep
\newdimen\cmidrulesep
\newdimen\cmidrulekern
\newdimen\defaultaddspace
\heavyrulewidth=.08em
\lightrulewidth=.05em
\cmidrulewidth=.03em
\belowrulesep=.65ex
\belowbottomsep=0pt
\aboverulesep=.4ex
\abovetopsep=0pt
\cmidrulesep=\doublerulesep
\cmidrulekern=.5em
\defaultaddspace=.5em
\newcount\@cmidla
\newcount\@cmidlb
\newdimen\@aboverulesep
\newdimen\@belowrulesep
\newcount\@thisruleclass
\newcount\@lastruleclass
");
  // booktabs.sty:53-118 — the rule machinery a document reaches when it
  // copies the REAL `\midrule`/`\toprule` verbatim over the binding's
  // simplified ones (l2kurz.tex:58-65 = booktabs.sty:67-71): the `\noalign{`
  // opened by `\ifnum0=`}\fi` is closed only by `\@BTendrule`'s
  // `\ifnum0=`{\fi}`, so with `\@BTrule` undefined the noalign body over-ran
  // to the end of the table and the alignment frame leaked through the whole
  // document (lshort-german l2kurz, 41 errors; Perl shares the gap). The
  // binding's own `\toprule`/`\midrule`/`\bottomrule` stay `\hline`-based;
  // longtable's `\@BLTrule` branch (booktabs.sty:103-108, cmidrule kerning
  // internals) reduces to `\@BTnormal`. Guard:
  // `perfect_kernel_batch56::booktabs_rule_machinery_closes_its_noalign`.
  TeX!(r"\@lastruleclass=0
\@ifundefined{@thisrulewidth}{\newdimen\@thisrulewidth}{}
\def\futurenonspacelet#1{\def\@BTcs{#1}\afterassignment\@BTfnslone\let\nexttoken= }
\def\@BTfnslone{\expandafter\futurelet\@BTcs\@BTfnsltwo}
\def\@BTfnsltwo{\expandafter\ifx\@BTcs\@sptoken\let\next=\@BTfnslthree
   \else\let\next=\nexttoken\fi \next}
\def\@BTfnslthree{\afterassignment\@BTfnslone\let\next= }
\def\@addspace[#1]{\global\@belowrulesep=#1\global\@thisruleclass=\tw@
  \futurelet\@tempa\@BTendrule}
\def\@BTrule[#1]{\let\@BTswitch\@BTnormal
  \global\@thisrulewidth=#1\relax
  \ifnum\@thisruleclass=\tw@\vskip\@aboverulesep\else
  \ifnum\@lastruleclass=\z@\vskip\@aboverulesep\else
  \ifnum\@lastruleclass=\@ne\vskip\doublerulesep\fi\fi\fi
  \@BTswitch}
\providecommand*\CT@arc@{}
\def\@BTnormal{{\CT@arc@\hrule\@height\@thisrulewidth}\futurenonspacelet\@tempa\@BTendrule}
\let\@BLTrule\@BTnormal
\let\@BTswitch\@BTnormal
\def\@BTendrule{\ifx\@tempa\toprule\global\@lastruleclass=\@thisruleclass
  \else\ifx\@tempa\midrule\global\@lastruleclass=\@thisruleclass
  \else\ifx\@tempa\bottomrule\global\@lastruleclass=\@thisruleclass
  \else\ifx\@tempa\cmidrule\global\@lastruleclass=\@thisruleclass
  \else\ifx\@tempa\specialrule\global\@lastruleclass=\@thisruleclass
  \else\ifx\@tempa\addlinespace\global\@lastruleclass=\@thisruleclass
  \else\global\@lastruleclass=\z@\fi\fi\fi\fi\fi\fi
  \ifnum\@lastruleclass=\@ne\relax\else\vskip\@belowrulesep\fi
  \ifnum0=`{\fi}}
");
});

/// Whether a booktabs rule or space is between rows. tabularray's own rules read their brackets otherwise.
fn between_measured_rows() -> bool { !package_loaded("tabularray") && between_rows() }

/// The dimension `length` begins with, 0 for no `<dimen>` (which `\lx@booktabs@width` reports of a rule's width).
fn booktabs_dimension(length: Tokens) -> Result<Dimension> {
  if !matches!(width_shape(&length.to_string()), WidthShape::Dimension) {
    return Ok(Dimension::default());
  }
  let (value, _) = read_braced(length, read_dimension)?;
  Ok(value)
}

fn last_rule_class() -> i64 {
  lookup_register_quiet("\\@lastruleclass").map_or(0, |class| class.value_of())
}

fn set_last_rule_class(class: i64) -> Result<()> {
  assign_register(
    "\\@lastruleclass",
    Number(class).into(),
    Some(Scope::Global),
    Vec::new(),
  )
}

/// Whether the next token but spaces is one of `names` or a copy, as `\futurenonspacelet` and `\ifx` find it.
fn next_token_is(names: &[&str]) -> Result<bool> {
  let mut read = Vec::new();
  while let Some(token) = read_token()? {
    read.push(token);
    if token.get_catcode() != Catcode::SPACE {
      break;
    }
  }
  let found = read
    .last()
    .is_some_and(|token| names.iter().any(|name| x_equals(token, &T_CS!(*name))));
  unread(Tokens::new(read));
  Ok(found)
}

/// How a booktabs rule width reads as a TeX `<dimen>` (tex.web §448-458).
enum WidthShape {
  /// A factor and a unit (`.5pt`, `2.5\arrayrulewidth`), or a register or macro (`\heavyrulewidth`).
  Dimension,
  /// A number with no unit (`0`): "Illegal unit of measure (pt inserted)".
  NoUnit,
  /// No number (`lr`, a typo for `(lr)`): "Missing number, treated as zero".
  NoNumber,
}

fn width_shape(width: &str) -> WidthShape {
  static DIMENSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      // TeX's unit keywords ignore case (tex.web §407 scan_keyword: `\toprule[1PT]`).
      r"(?i)^\s*[-+\s]*(?:(?:\d+[.,]?\d*|[.,]\d+)\s*(?:true\s*)?(?:pt|pc|in|bp|cm|mm|dd|cc|sp|em|ex|px|nd|nc)|(?:\d+[.,]?\d*|[.,]\d+)?\s*\\[A-Za-z@])",
    )
    .unwrap()
  });
  static NUMBER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*[-+\s]*(?:\d|[.,]\d)").unwrap());
  if DIMENSION.is_match(width) {
    WidthShape::Dimension
  } else if NUMBER.is_match(width) {
    WidthShape::NoUnit
  } else {
    WidthShape::NoNumber
  }
}
