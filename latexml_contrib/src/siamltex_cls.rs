use latexml_package::prelude::*;

use crate::siam_numbering::numbered_by_section;

/// Push an `{AMS}`/`{AM}`/`{PII}` classification environment's digested body
/// into the document `frontmatter` as `<ltx:classification scheme=…>`, instead
/// of constructing it inline where the env was invoked. Mirrors Perl
/// siamltex.cls.ltxml (`classification_tokens_for_env` → `\@add@frontmatter`)
/// and OmniBus's `push_keyword_body_to_frontmatter`, just scheme-parameterized.
/// Floating is REQUIRED because these envs are routinely used INSIDE
/// `\begin{abstract}…\end{abstract}` (SIAM house style), where an inline
/// `<ltx:classification>` is a content-model violation
/// ("ltx:classification isn't allowed in ltx:abstract"). Witness 2009.00379.
fn push_classification_to_frontmatter(
  whatsit: &mut Whatsit,
  scheme: &str,
  name: Option<&str>,
) -> Result<Vec<Digested>> {
  use latexml_core::{BoxOps, common::store::Stored};
  if let Some(body) = whatsit.get_body()? {
    let mut attrs: rustc_hash::FxHashMap<String, String> = rustc_hash::FxHashMap::default();
    attrs.insert("scheme".to_string(), scheme.to_string());
    if let Some(name) = name {
      attrs.insert("name".to_string(), name.to_string());
    }
    let entry = document::tag::TagData {
      tag:     "ltx:classification".to_string(),
      attr:    attrs,
      content: vec![document::tag::TagContent::Box(body)],
    };
    with_value_mut("frontmatter", |val_opt| {
      if let Some(Stored::HashTagData(frnt)) = val_opt {
        frnt
          .entry("ltx:classification".to_string())
          .or_default()
          .push(entry);
      }
    });
  }
  Ok(Vec::new())
}

LoadDefinitions!({
  LoadClass!("OmniBus");
  // siamltex.cls:694-696: the headings of `{keywords}`, `{AMS}` and `{AM}`, which `{@abssec}` ends with a period
  DefMacro!("\\lx@keywords@name", "Key words.\\lx@nobreakspace");
  // siamltex.cls:156-175: `\maketitle` marks the title block's notes in `\fnsymbol` and resets the counter after it
  // (0903.0014: "BELTRAME∗† AND UWE THIELE‡", the `\footnotetext[n]`s after `\maketitle` the same); a versioned copy's
  // too (siamltex1213.cls:151-169, 1503.07490; siamltex704, 1410.1012).
  latexml_package::engine::latex_constructs::declare_fnsymbol_title_block("siamltex", None)?;
  RequirePackage!("amsthm");
  // A copy of the class the paper edited to load the algorithm packages (2210.03478's siamltex.cls:299-300
  // `\usepackage{algorithmicx,algorithm}` `\usepackage{algpseudocode}`; the distributed class loads none) decides them.
  crate::shipped_class::require_shipped_algorithm_packages("cls")?;
  // siamltex.cls:459-476 (and :756-759): the theorems share one counter, numbered within the section unless the
  // `onethmnum` option (:102); `{example}`, `{remark}` and `{defthm}` among them. Declared here as the class does, the
  // OmniBus theorem set, which declares only free names (OXIDIZED_DESIGN #533), no longer renumbers them all within the
  // section at the first `{remark}` (2312.13144: "Remark 2.1", "Theorem 3.1" as the PDF prints them).
  RawTeX!(
    r"\newif\if@onethmnum
\@expandtwoargs\in@{,onethmnum,}{,\@classoptionslist,}\ifin@\@onethmnumtrue\fi
\if@onethmnum
  \newtheorem{theorem}{Theorem}
\else
  \newtheorem{theorem}{Theorem}[section]
\fi
\newtheorem{lemma}[theorem]{Lemma}
\newtheorem{corollary}[theorem]{Corollary}
\newtheorem{proposition}[theorem]{Proposition}
\newtheorem{definition}[theorem]{Definition}
\newtheorem{example}[theorem]{Example}
\newtheorem{remark}[theorem]{Remark}
\newtheorem{defthm}[theorem]{Definition and Theorem}"
  );
  // siamltex.cls:710-728 (every edition, siamltex704's and siamltexmm's too), under `\if@compatibility\else`: equations,
  // figures and tables are numbered within the section unless a `one…num` option says otherwise (1605.03267), or the
  // document is `\documentstyle` (math9911145).
  let compatibility = lookup_bool("2.09_COMPATIBILITY");
  let copy = crate::shipped_class::shipped_class_text("siamltex")?;
  for (counter, option) in [
    ("equation", "oneeqnum"),
    ("figure", "onefignum"),
    ("table", "onetabnum"),
  ] {
    if !compatibility && numbered_by_section(copy.as_deref(), counter, option)? {
      raw_tex(&s!(r"\counterwithin{{{counter}}}{{section}}"))?;
    }
  }
  Let!("\\Appendix", "\\appendix");
  // Perl siamltex.cls.ltxml L27-40: `classification_tokens_for_env` unreads
  // `\@add@frontmatter{ltx:classification}[scheme=<TYPE>]{body}` via
  // `afterDigestBody` — i.e. it FLOATS the classification into the document
  // frontmatter rather than emitting it inline. We must do the same (not the
  // earlier direct-inline-XML form): SIAM papers put `\begin{AMS}…\end{AMS}`
  // INSIDE `\begin{abstract}`, and an inline `<ltx:classification>` there is a
  // content-model violation. Witness 2009.00379 (`{keywords}`+`{AMS}` inside
  // `{abstract}`; `{keywords}` already floats via OmniBus, `{AMS}` did not).
  DefEnvironment!("{AMS}", "",
    after_digest_body => sub[whatsit] { push_classification_to_frontmatter(whatsit, "AMS", Some("AMS subject classifications. ")) });
  DefEnvironment!("{AM}", "",
    after_digest_body => sub[whatsit] { push_classification_to_frontmatter(whatsit, "AM", Some("AMS subject classification. ")) });
  DefEnvironment!("{PII}", "",
    after_digest_body => sub[whatsit] { push_classification_to_frontmatter(whatsit, "PII", None) });
  DefMacro!(T_CS!("\\begin{romannum}"), None, "\\begin{enumerate}");
  DefMacro!(T_CS!("\\end{romannum}"), None, "\\end{enumerate}");
  DefMacro!(T_CS!("\\begin{remunerate}"), None, "\\begin{enumerate}");
  DefMacro!(T_CS!("\\end{remunerate}"), None, "\\end{enumerate}");
  DefMacro!("\\sixptsize", "\\@setfontsize\\sixptsize{6}{8}");
  DefMacro!("\\fiveptsize", "\\@setfontsize\\fiveptsize{5}{7}");
  DefMacro!(
    "\\simac",
    "SIAM J{\\fiveptsize OURNAL} M{\\fiveptsize ACRO}"
  );
  DefMacro!(
    "\\siap",
    "SIAM J.\\ A{\\fiveptsize PPL.} M{\\fiveptsize ATH}"
  );
  DefMacro!("\\sicomp", "SIAM J.\\ C{\\fiveptsize OMPUT}");
  DefMacro!(
    "\\sicon",
    "SIAM J.\\ C{\\fiveptsize ONTROL}  O{\\fiveptsize PTIM}"
  );
  DefMacro!(
    "\\sidma",
    "SIAM J.\\ D{\\fiveptsize ISCRETE} M{\\fiveptsize ATH}"
  );
  DefMacro!(
    "\\sima",
    "SIAM J.\\ M{\\fiveptsize ATH.} A{\\fiveptsize NAL}"
  );
  DefMacro!(
    "\\simax",
    "SIAM J.\\ M{\\fiveptsize ATRIX} A{\\fiveptsize NAL.} A{\\fiveptsize PPL}"
  );
  DefMacro!(
    "\\sinum",
    "SIAM J.\\ N{\\fiveptsize UMER.} A{\\fiveptsize NAL}"
  );
  DefMacro!("\\siopt", "SIAM J.\\ O{\\fiveptsize PTIM}");
  DefMacro!(
    "\\sisc",
    "SIAM J.\\ S{\\fiveptsize CI.} C{\\fiveptsize OMPUT}"
  );
  DefMacro!("\\sirev", "SIAM R{\\fiveptsize EV}");
  // siamltex1213.cls:184-204 (siamltex704.cls:189-209): `\slugger{journal}{year}{vol}{no}{pages}` stores the slug
  // line, the journal's copyright and volume note `\@maketitle` sets above the title (:211). Print furniture, so
  // stored and never typeset; the journal macros it names (`\sisc`, …) stay unexpanded (math0610498, 1410.0201,
  // 1410.1612).
  RawTeX!(
    r"\def\@translation{}
\def\slugger#1#2#3#4#5{\gdef\@slugger{\thispagestyle{plain}%
\vspace*{-36pt}
{\sixptsize\baselineskip10pt
\noindent
\expandafter\csname#1\endcsname.\hspace*{\fill}
{\scriptsize{\copyright}} #2 Society for Industrial and
Applied\vspace*{-1.2mm}  Mathematics\\
Vol.\ #3, No.\ #4, pp.\ #5
\hspace*{\fill} \@translation\par}
\normalsize\vskip19.7pt}}
\def\@slugger{}"
  );
  DefMacro!("\\contentsname", "Contents");
  DefMacro!("\\listfigurename", "List of Figures");
  DefMacro!("\\listtablename", "List of Tables");
  DefMacro!("\\refname", "References");
  DefMacro!("\\indexname", "Index");
  DefMacro!("\\figurename", "Fig.");
  DefMacro!("\\tablename", "Table");
  DefMacro!("\\partname", "Part");
  DefMacro!("\\appendixname", "Appendix");
  DefMacro!("\\abstractname", "Abstract");
  DefMacro!("\\keywordsname", "Key words");
  DefMacro!("\\AMSname", "AMS subject classifications");
  DefMacro!("\\AMname", "AMS subject classification");
  DefMacro!("\\PIIname", "PII");
  DefMacro!(
    "\\URL",
    "\\protect\\\\ \\hspace*{15.37pt}http://www.siam.org/journals/"
  );
  DefMacro!("\\sameauthor", "\\relax");
  DefMacro!("\\const", "\\mathop{\\operator@font const}\\nolimits");
  DefMacro!("\\diag", "\\mathop{\\operator@font diag}\\nolimits");
  DefMacro!("\\grad", "\\mathop{\\operator@font grad}\\nolimits");
  DefMacro!("\\Range", "\\mathop{\\operator@font Range}\\nolimits");
  DefMacro!("\\rank", "\\mathop{\\operator@font rank}\\nolimits");
  DefMacro!("\\supp", "\\mathop{\\operator@font supp}\\nolimits");
});
