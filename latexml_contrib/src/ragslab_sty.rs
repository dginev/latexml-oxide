//! ragslab.sty (Resilient AI + Grounded Sensing preprint style, loaded on `article`), whose title API "mirrors the
//! FAIR/Meta template": the paper's copy read raw, for its palette, logos, layout and `\beginappendix`; then the
//! fairmeta family's frontmatter (`meta_class.rs`), so `\author[1,2]{…}` links each author to the `\affiliation[1]{…}`
//! its marks cite, and the metadata band's lines (`\metadata[<label>]{…}`, `\date`, `\correspondence`, `\code`,
//! `\projectpage`) are frontmatter with the label the copy prints (ragslab.sty:140-161; 2610.22523; OD #1070).
//!
//! ragslab.sty (v0.3, 2026/10/01) stores `\author[marks]{name}`, `\affiliation[mark]{text}`, `\contribution`,
//! `\abstract` and `\metadata[label]{value}` (`\date`, `\correspondence`, `\code`, `\projectpage` are its calls of it,
//! :158-161) in `\reslab@*list` accumulators (`\reslab@addtolist`, :131-152), which its `\maketitle` (:278-284) prints
//! in a tcolorbox card. Read raw, the locked `\author`/`\title`/`\abstract`/`\maketitle` refuse the copy's: the names
//! lose their marks, and the replayed card prints the affiliations and metadata as a picture after the abstract, the
//! first name dropped; Perl has no binding. Here the copy is read raw (`input_shipped_package`), the refused
//! `\maketitle` is set aside but for the card's logo strip, printed nowhere else (`\lx@dropped@maketitle` replays
//! `\reslabrenderlogos` as a paragraph of its own: 2610.22523's three logos, revRAGSLAB B1), and the fairmeta routing
//! (`meta_class::install_meta_class_frontmatter`: marks through
//! `\lx@add@creator[annotations]`/`\lx@add@contact[label]`) is installed. `\metadata[label]{value}` is
//! `\lx@add@pubnote[role=metadata,name={label:~}]` (FIDELITY_CHARTER §4), `\correspondence` the same with
//! `role=correspondence` (an `ltx:note` has no `name` for the label), `\date` the document's `ltx:date` named "Date:".
//! 2610.22523's last `\affiliation` is left open over its `\date`/`\correspondence`/`\code` calls; pdflatex reads them
//! inside it, and so does the contact, which keeps the paragraph end as a trailing newline. Guard
//! `06_cluster_frontmatter::frontmatter_ragslab_marks_link_affiliations` (repro `stand-in-copies/ragslab`, the real
//! copy less its comment lines, local only: the repros README). (OD #1070)
use latexml_package::{prelude::*, shipped_class::input_shipped_package};

LoadDefinitions!({
  input_shipped_package()?;
  // The copy's `\maketitle` (:278-284) typesets its lists in a tcolorbox card; the lock refused it, and its replay
  // would print the card, its lists now empty, beside the frontmatter (2610.22523: a picture after the abstract).
  // Only the card's logo strip (`\supportlogo`/`\lablogo`, :137-165) is printed nowhere else: it stays, a block of
  // its own (revRAGSLAB B1; 2610.22523's three logos).
  DefMacro!(
    "\\lx@dropped@maketitle",
    "\\ifdefined\\reslabrenderlogos\\par\\noindent\\reslabrenderlogos\\par\\fi"
  );
  // (the copy's `\beginappendix` prints its "Appendix" heading, :286; the shared one is a bare `\appendix`)
  Let!("\\lx@ragslab@beginappendix", "\\beginappendix");
  crate::meta_class::install_meta_class_frontmatter()?;
  if IsDefined!(&T_CS!("\\lx@ragslab@beginappendix")) {
    Let!("\\beginappendix", "\\lx@ragslab@beginappendix");
  }
  // A metadata line prints "<label>: <value>" (:151-152): a publication note named by its label. `\code` and
  // `\projectpage` are the copy's calls of it (:160-161), `\correspondence` too (:159), its role the family's.
  DefMacro!(
    "\\metadata[]{}",
    "\\lx@add@pubnote[role=metadata,name={#1:~}]{#2}"
  );
  DefMacro!(
    "\\correspondence{}",
    "\\lx@add@pubnote[role=correspondence,name={Correspondence:~}]{#1}"
  );
  // `\date` is the copy's "Date:" line (:158), the document's date.
  DefMacro!(
    "\\date{}",
    "\\gdef\\@date{#1}\\lx@add@date[role=creation,name={Date:}]{#1}"
  );
});
