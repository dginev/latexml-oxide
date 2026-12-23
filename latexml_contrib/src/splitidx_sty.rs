//! splitidx.sty: `\printindex[<shortcut>]` inputs what an external run makes of the entries, which never happens here, so
//! every `\sindex` was lost (1406.3514, 2208.03817, 2504.16617). The raw package stays; its writer files an entry as a mark,
//! in the kernel's index or in the list `<shortcut>`, and a named index's input is that list, printed as imakeidx's are.
use latexml_package::prelude::*;

LoadDefinitions!({
  RawTeX!(r"\let\lx@splitidx@kernel@index\index");
  InputDefinitions!("splitidx", noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  crate::imakeidx_sty::define_named_index_print()?;
  // :109-151 `\@wrsindex[<shortcut>]{<entry>}`, which `\sindex` (:101-105) calls in a group of its own under `\@sanitize`:
  // the mark reads its entry itself. `idx` is the shortcut of the index without one (:112, :236); an index not declared
  // is an Error only under the option `split` (:133-143), and its entry is kept.
  RawTeX!(
    r"\def\@wrsindex{\endgroup\@ifnextchar[\lx@splitidx@index\lx@splitidx@kernel@index}
\def\lx@splitidx@index[#1]{\def\lx@splitidx@temp{#1}\def\lx@splitidx@idx{idx}%
  \ifx\lx@splitidx@temp\@empty\let\lx@splitidx@temp\lx@splitidx@idx\fi
  \ifx\lx@splitidx@temp\lx@splitidx@idx\expandafter\lx@splitidx@kernel@index\else\lx@splitidx@inlist{#1}\fi}
\def\lx@splitidx@inlist#1\fi{\fi\if@splitidx\expandafter\ifx\csname @indexfile@#1\endcsname\relax
  \PackageError{splitidx}{Index entry for not existing index}{Declare `#1' with \string\newindex.}\fi\fi
  \lx@index@inlist{#1}}"
  );
  // :227-242, the input of `\jobname-<shortcut>.ind`
  RawTeX!(
    r"\def\@@printindex[#1][#2]{\begingroup
  \edef\indexshortcut{#1}\def\lx@splitidx@idx{idx}\def\indexname{#2}%
  \ifx\indexshortcut\lx@splitidx@idx\@input@{\jobname.ind}\else\lx@imakeidx@print{#1}\fi
\endgroup\csname printindex@endhook\endcsname}"
  );
});
