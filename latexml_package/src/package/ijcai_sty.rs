use crate::{package::natbib_sty::natbib_invocation, prelude::*};

/// This binding's frontmatter conventions (the observer's, OXIDIZED_DESIGN_DIVERGENCES #837), declared at its load
/// (`declare_frontmatter_conventions`, user ruling 2026-10-28: each binding declares its own):
/// the `\emails` line under the affiliations (ijcai19.sty:127-130), a class's address list: placed by spelling, else
/// by author order, else the block (`owner=sequence`, OD #908; 2105.02711, 1905.13566, 2308.08563).
pub const FRONTMATTER_CONVENTIONS: FmConventions = FmConventions {
  name: "ijcai",
  binding: "ijcai.sty",
  email_owner: FmEmailOwner::SpelledElseOrder,
  cite: "ijcai.sty.ltxml:50-53 (`\\emails`, `labelseq=author`); OD #908 (2105.02711, 1905.13566, 2308.08563)",
  block_breaks: &[
    ("\\affiliations", FmBreakKind::Section),
    ("\\emails", FmBreakKind::Section),
  ],
  ..FM_KERNEL_CONVENTIONS
};

/// IJCAI's bracketed citation `cs` (the borrowed natbib's form) over `keys`, its one optional argument the note after
/// the list, in IJCAI's punctuation for this citation alone: `[`, `]`, ";" between entries and between the years of
/// one author, ", " before a year and before the note (ijcai21.sty:284-314 `\@icite`, `\@citex`).
fn ijcai_bracketed(cs: &str, args: Vec<ArgWrap>) -> Result<Tokens> {
  let mut it = args.into_iter();
  let note: Option<Tokens> = it.next().unwrap().into();
  let keys: Tokens = it.next().unwrap().into();
  let mut tokens = vec![T_CS!("\\bgroup"), T_CS!("\\lx@ijcai@citepunct")];
  tokens.extend(natbib_invocation(cs, None, note, None, keys).unlist());
  tokens.push(T_CS!("\\egroup"));
  Ok(Tokens::new(tokens))
}

#[rustfmt::skip]
LoadDefinitions!({
  // (this binding's frontmatter conventions, first: OXIDIZED_DESIGN_DIVERGENCES #837)
  declare_frontmatter_conventions(&FRONTMATTER_CONVENTIONS);
  // Perl: ijcai.sty.ltxml (PR #2767)
  // borrow a few of the cite-related definitions from natbib, which no IJCAI style loads (Perl ijcai.sty.ltxml:21
  // loads it): a document's own `\newcommand{\citename}` stands (1908.06976, ar5iv #249).
  let natbib_before = package_loaded("natbib");
  require_package_borrowed("natbib")?;
  // The style's own cite commands (1908.06976's ijcai.sty:4-9, ijcai21.sty:287-292) and latex.ltx:17773's `\bibstyle`.
  claim_borrowed_meanings(&["\\citeauthor", "\\citeyear", "\\bibstyle"]);
  // IJCAI's `\cite` "[Author, Year; Year]" and `\shortcite` "[Year]" (ijcai21.sty:286-288, ijcai19..25 alike), not
  // natbib's textual forms; a document's own `\citet`/`\citep` over them stand, as in LaTeX, where IJCAI defines
  // neither (2107.13646, 2505.14566, 2002.10610).
  DefPrimitive!("\\lx@ijcai@citepunct", {
    for (key, value) in [("CITE_OPEN", "["), ("CITE_CLOSE", "]"), ("CITE_SEPARATOR", ";"), ("CITE_YY_SEPARATOR", ";"),
      ("CITE_AY_SEPARATOR", ","), ("CITE_NOTE_SEPARATOR", ",")] {
      assign_value(key, Stored::Token(T_OTHER!(value)), None);
    }
    assign_value("CITE_STYLE", pin("authoryear"), None);
  });
  DefMacro!("\\cite[] Semiverbatim", sub[args] { ijcai_bracketed("\\lx@natbib@cite@parenthetical", args) });
  DefMacro!("\\shortcite[] Semiverbatim", sub[args] { ijcai_bracketed("\\lx@natbib@citeyearpar", args) });
  if !natbib_before {
    for cs in ["\\citet", "\\citep"] {
      assign_value(&s!("{cs}:locked"), false, Some(Scope::Global));
    }
  }

  // \author{} : used once, separates multiple authors by \and (\And for last), followed by \\ !!!
  // Bizarrely, \affiliations and \emails should be WITHIN \author!
  // \affiliations{} gives \\ separated set of affiliations, corresponding to author in order
  // \emails{} gives a ", " separated set of emails, corresponding to author in order
  // If the association isn't "obvious" (one-to-one, or only a single affil?),
  // the author is expected to use $^{1,2}$ superscript markers!!
  Let!("\\AND",      "\\and");
  Let!("\\And",      "\\and");
  Let!("\\leftcite", "\\cite");
  // ijcai24.sty:62 `\pubnote` sets its text in the running head, no label (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921) (2406.14201).
  DefMacro!("\\pubnote{}", "\\lx@add@pubnote[role=note,name={}]{#1}");

  // These are used as separators WITHIN \author, so...
  def_macro_noop("\\affiliations")?;
  def_macro_noop("\\emails")?;

  // `\author{}` → the shared sectioned-author splitter. The `\lx@ijcai@*`
  // machinery it drives now lives in the engine (base_utilities.rs), so a
  // raw-loaded ijcai derivative (e.g. ttm.sty) that never loads this binding
  // still gets the same split via the `\lx@add@authors` marker-branch.
  // Affiliations are `\\`-separated; the `\emails` list is placed as a class's address list (OD #908).
  DefMacro!("\\author{}", "\\lx@ijcai@authorsplit#1\\affiliations\\done");
  // The marks the `\maketitle` of the paper's copy, read after this binding as its stand-in's, sets (ijcai19.sty:103;
  // 1905.01044, 2312.13223).
  crate::shipped_class::declare_stand_in_copy_title_marks(crate::shipped_class::FNSYMBOL_TITLE_MARKS)?;
});
