//! Stub for widetext.sty (revtex-style wide-text environment).
//!
//! widetext.sty provides {widetext} env which renders body across
//! the full page width in two-column mode. For XML output the column
//! distinction doesn't matter; render body transparently.
//!
//! Witness: 2503.01409 (mnras paper with `\usepackage{widetext}` +
//! `\begin{widetext}...\end{widetext}`).
use latexml_package::prelude::*;

LoadDefinitions!({
  // Both are set at the text width, as cuted's `{strip}` sets them (cuted.sty:219-220 `\hsize\textwidth
  // \@parboxrestore`, cuted_sty.rs).
  DefEnvironment!("{widetext}", "#body", before_digest => { set_text_block_width()?; });
  // widetext.sty L56-57: `\IfFileExists{cuted.sty}{\RequirePackage{cuted}}`.
  // cuted.sty L176/189 defines `\strip`/`\endstrip` as a `{strip}` env
  // for full-page-width blocks at top/bottom in two-column mode. Our
  // widetext binding bypasses raw load, so cuted's strip env doesn't
  // register. Render body transparently (no column distinction in
  // HTML/XML). Witness 2403.05215 (SAJ paper using widetext + saj.sty).
  DefEnvironment!("{strip}", "#body", before_digest => { set_text_block_width()?; });
  // Paper-bundled widetext.sty variants (e.g. Liam Huang's article-cls
  // adaptation, witness 2205.00850) define `\wttlinewidth` as a
  // separator-rule thickness via `\newlength\wttlinewidth`. Our binding
  // intercepts the raw `\newlength` call, so register the length here.
  DefRegister!("\\wttlinewidth" => Dimension!("0.4pt"));
});
