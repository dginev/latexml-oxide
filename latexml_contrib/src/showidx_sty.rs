//! showidx.sty — prints each index entry in the margin beside its `\index`. The entries stay index marks: the raw
//! package's `\@showidx` set the words in the running text and left no mark (1811.08870, 2509.16807), and its
//! two-argument `\@wrindex` (:57), which hyperref.sty:7943 puts back, broke `\sindex` (2504.16617).
use latexml_package::prelude::*;

LoadDefinitions!({
  RawTeX!(
    r"\let\lx@showidx@index\index\let\lx@showidx@@index\@index
\let\lx@showidx@makeindex\makeindex\let\lx@showidx@@wrindex\@wrindex"
  );
  InputDefinitions!("showidx", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  RawTeX!(
    r"\let\index\lx@showidx@index\let\@index\lx@showidx@@index
\let\makeindex\lx@showidx@makeindex\let\@wrindex\lx@showidx@@wrindex"
  );
});
