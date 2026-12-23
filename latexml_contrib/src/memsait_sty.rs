//! memsait.sty (Memorie della SAIt, LaTeX 2.09, not in TeX Live) and its copies for meetings, read raw: `{opening}`, in
//! the preamble, stores the title page (memsait.sty:344-346) and `\begin{document}` prints it (:420-424).
//! astro-ph0006391, astro-ph0007431, astro-ph9801319.
use latexml_package::{
  prelude::*,
  shipped_class::{
    RawRead, input_shipped_package, read_raw, requested_shipped_class, stand_in_request,
  },
};

LoadDefinitions!({
  // (latex209.def:144-150 reads the style's `.cls` before its `.sty`: astro-ph9612002 ships one)
  let name = stand_in_request()?;
  let read = if requested_shipped_class(&name)?.is_some() {
    read_raw(&RawRead {
      shipped: true,
      ..RawRead::new(&name, "cls")
    })?
  } else {
    input_shipped_package()?
  };
  if !read {
    LoadClass!("OmniBus");
  }
  // An `\institute` is the authors' given since the one before it (:379-387 `\printaut`), or, marked, those who show its
  // marks. The date line is `\received`'s, else `\date`'s (:455).
  RawTeX!(
    r"\def\opening{}\def\endopening{}
\def\author#1{\lx@add@authors@append{#1}}
\def\institute#1{\lx@add@affiliation@shared[annotate=run]{#1}}
\def\title#1{\lx@add@title{#1}}
\def\subtitle#1{\lx@add@subtitle{#1}}
\def\received#1{\lx@add@date[role=received]{#1}}"
  );
});
