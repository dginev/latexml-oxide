//! svglobal.clo (`\documentclass[global]{svjour}`), bound where TeX finds none (`author_files::BOUND_WHERE_ABSENT`):
//! 0710.3603's copy; its `\subclass` (svglobal.clo:66-68) is sv_support's.
use crate::prelude::*;

LoadDefinitions!({
  RawTeX!(r"\ProvidesFile{svglobal.clo}[1998/04/23 v1.0 style option for unspecific journals]");
});
