//! MRM.cls — Wiley "Magnetic Resonance in Medicine" journal class (the
//! WileyNJD author-template family). Not raw-loaded (a `.cls`) → the unbound
//! `\documentclass{MRM}` falls back to OmniBus, which supplies `\title`,
//! `\address`, the abstract and most of the `\org*` address helpers. This
//! binding adds only the Wiley frontmatter macros OmniBus leaves undefined so
//! the author block, ORCID, corresponding-author and funding lines render as
//! structured frontmatter instead of leaking. Witness 2509.13644.
use latexml_package::prelude::*;

use crate::{
  shipped_class::{class_code_lets, shipped_class_text},
  wileynjd_cls::WILEY_ABSTRACT,
};

LoadDefinitions!({
  LoadClass!("OmniBus");
  // A real `.cls` binding owns its dependency loading (the unbound-class dep
  // scan is short-circuited once we bind MRM). MRM.cls pulls in the usual
  // AMS math stack and hyperref (for \href/\url — used by \orcid and body links).
  // Not xcolor (see the sn-jnl.cls option-conflict note). Witness 2509.13644
  // (\text in the abstract, \href in \orcid). Not natbib: MRM.cls:2441-2442 loads it
  // under its `AMA` option, `\usepackage[numbers,super]{NJDnatbib}` (or natbib), where
  // the paper's copy loads it with those options; an optionless one loaded here
  // first left 2506.14995 author-year where its PDF has superscripts.
  RequirePackage!("amsmath");
  RequirePackage!("amssymb");
  RequirePackage!("hyperref");

  // \author[aff-idx]{name}{orcid} — Wiley's three-part author. Drop the numeric
  // affiliation index (its meaning is carried by the matching \address[idx]);
  // render the name as a creator and attach the ORCID as a contact.
  DefMacro!(
    "\\author[]{}{}",
    "\\lx@add@creator[role=author]{#2}\\ifx&#3&\\else\\lx@add@orcid{#3}\\fi"
  );
  // \orcid{id} — used inline (matching sn-jnl.cls). Render the shared iD logo
  // linked to the author's orcid.org page, via the kernel `\lx@orcidlink` asset;
  // an iD given as its orcid.org address is the iD (`\lx@orcid@id`, OXIDIZED_DESIGN_DIVERGENCES #616).
  DefMacro!(
    "\\orcid{}",
    "\\expandafter\\lx@orcidlink\\expandafter{\\lx@orcid@id{#1}}{\\lx@orcidlogo}"
  );
  // \authormark{...} — running-head author; redundant with the creator names.
  def_macro_noop("\\authormark{}")?;
  // \state{...} — a US-state address component. OmniBus deliberately omits it
  // (it collides with a \newcount \state in some classes); safe to pass through
  // here where MRM uses it purely as \orgaddress{\state{NY}, \country{USA}}.
  def_macro_identity("\\state{}")?;
  // \corres{text} — corresponding-author block (name, address, \email{...}).
  DefMacro!(
    "\\corres{}",
    "\\lx@add@frontmatter{ltx:note}[role=corresponding]{#1}"
  );
  // \finfo{text} — funding information, carrying \fundingAgency/\fundingNumber.
  DefMacro!(
    "\\finfo{}",
    "\\lx@add@frontmatter{ltx:note}[role=funding]{#1}"
  );
  def_macro_identity("\\fundingAgency{}")?;
  def_macro_identity("\\fundingNumber{}")?;
  // \citen{keys} — MRM's bare numeric citation (cite.sty convention); map to
  // \cite so references resolve rather than erroring. Witness 2509.13644.
  DefMacro!("\\citen{}", "\\cite{#1}");
  // MRM.cls:1581-1589 (every copy seen: 2506.14995, 2202.01479's mrm.cls, 2409.04353, 2511.23135, 2608.27212):
  // `\abstract[2][]` sets its text under `\let\section\@abssection`, so the template's `\section{Purpose}` in the
  // abstract is a run-in bold "Purpose:" (were sections nested in the abstract, numbering the body's from 5); its
  // heading names the abstract, as the family's (`wileynjd_cls`). `\@abssection` is the copy's own (:1573-1575, read
  // after this binding); the class's, defined here where the paper ships none or its copy is not read: document-wide,
  // as the class's at load, so globally, and each only while undefined (a paper's own stays its own).
  RawTeX!(
    r"\def\lx@mrm@abssection{%
\ifx\abssection\@undefined\long\gdef\abssection{\@ifstar{\@abssection}{\@@abssection}}\fi
\ifx\@abssection\@undefined\long\gdef\@abssection##1{{\par\textbf{##1:}\ }}\fi
\ifx\@@abssection\@undefined\long\gdef\@@abssection##1{{\par\textbf{##1:}\ }}\fi}"
  );
  let copy = shipped_class_text("MRM")?;
  if copy.is_none() {
    RawTeX!(r"\lx@mrm@abssection");
  }
  RawTeX!(WILEY_ABSTRACT);
  if copy
    .as_deref()
    .is_none_or(|text| class_code_lets(text, "\\section", "\\@abssection"))
  {
    DefMacro!("\\abstract[]{}", sub[(heading, text)] {
      let text: Tokens = text;
      // (a copy the loader did not read, `content::copy_is_the_stood_in_file`, defined none of the three)
      let mut call = vec![T_CS!("\\lx@mrm@abssection"), T_CS!("\\lx@wiley@abstract"), T_BEGIN!()];
      call.extend(heading.map(Tokens::unlist).unwrap_or_default());
      call.extend([T_END!(), T_BEGIN!()]);
      // (the `\let` heads a text there is: an empty `\abstract{}` adds no abstract, `\lx@add@frontmatter`)
      if !text.to_string().trim().is_empty() {
        call.extend([T_CS!("\\let"), T_CS!("\\section"), T_CS!("\\@abssection")]);
      }
      call.extend(text.unlist());
      call.push(T_END!());
      Tokens::new(call)
    });
  } else {
    DefMacro!("\\abstract[]{}", "\\lx@wiley@abstract{#1}{#2}");
  }
});
