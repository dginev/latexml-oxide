//! svepj.clo (`\documentclass[epj]{svjour}`), bound where TeX finds none (`author_files::BOUND_WHERE_ABSENT`):
//! hep-ph0504019's copy (svjour.cls:87-95); hep-lat0604004, hep-lat0606006, nucl-ex0607018.
use crate::prelude::*;

LoadDefinitions!({
  // svepj.clo:23-29, :44. `leqno` is the class binding's, passed to article (svjour_cls.rs) where svepj.clo:27 reads
  // leqno.clo.
  RawTeX!(
    r"\ProvidesFile{svepj.clo}[2002/03/11 v1.2 style option for The European Physical Journal]
\DeclareOption{leqno}{}
\let\if@nopacs\iffalse
\DeclareOption{nopacs}{\let\if@nopacs\iftrue}
\let\if@mathematic\iffalse"
  );
  // svepj.clo:32-44: a full-width one-column title head, layout only (aa_support_sty.rs's `\hugehead` likewise)
  def_macro_noop("\\hugehead")?;
});
