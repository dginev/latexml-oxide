//! underscore-ltx.sty — the LaTeX kernel's first aid for underscore.sty.
//!
//! The kernel loads it right after underscore.sty
//! (latex2e-first-aid-for-external-files.ltx:176-177); Perl has no binding. The
//! underscore binding already defines `_` so (`ACTIVE_UNDERSCORE`), for the
//! releases without this file.
//! The first-aid `_` is `\protected` and a literal `_` inside a `\csname`
//! (underscore-ltx.sty:38-51), so a file name keeps its underscore:
//! `\input{sections/logic_T}` read `sections/logic\textunderscoreT` (arXiv
//! 2606.31852, once PDF output ran its `\ifpdf\usepackage{underscore}`; the
//! file name is expanded as `\set@curr@file` does it,
//! `gullet::expand_as_csname_text`). Guard: `class_census::underscore_first_aid_file_name`.
use latexml_package::{package::underscore_sty::ACTIVE_UNDERSCORE, prelude::*};

#[rustfmt::skip]
LoadDefinitions!({
  raw_tex(ACTIVE_UNDERSCORE)?;
});
