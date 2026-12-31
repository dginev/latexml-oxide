//! kao.sty (kaobook, kaohandt): the paper's own file, read raw, with `\caption` a plain macro when its hook copies it.
//!
//! No TeX Live carries kao.sty; each document ships its copy, whose `\AtBeginEnvironment{figure}` (and `{table}`)
//! does `\let\oldcaption\caption` and then `\RenewDocumentCommand{\caption}` over `\oldcaption`. Under the KOMA-Script
//! of the papers' years `\caption` was a macro; today's tocbasic makes it an ltcmd command at `\begin{document}`
//! (tocbasic.sty:1354-1369, :1463), the `\let` copies only the wrapper around `\caption code` (latex.ltx:2969-2981),
//! and the caption calls itself for ever, in pdflatex too. The step restores the paper-year reading (OD #1626).
//! Witnesses: 2309.15446 2404.00617 2204.01782 2209.00616 2312.14850 2106.11974 2611.08997 2611.37960 2507.02970
//! 2503.03798 2608.11246 2607.22917.
use latexml_package::prelude::*;

LoadDefinitions!({
  // Without a kao.sty the read below reports the missing file, as for any package.
  if find_file("kao.sty", None).is_some() {
    // Before the read and ruled before `kao`: the chunk runs ahead of kao's under either label. The copy is
    // `\DeclareCommandCopy` (its own `\lx@kao@caption code`); a `\let` here would loop as kao's does.
    RawTeX!(
      r"\AddToHook{env/figure/begin}[lx-kao]{\DeclareCommandCopy\lx@kao@caption\caption \def\caption{\lx@kao@caption}}
\AddToHook{env/table/begin}[lx-kao]{\DeclareCommandCopy\lx@kao@caption\caption \def\caption{\lx@kao@caption}}
\DeclareHookRule{env/figure/begin}{lx-kao}{before}{kao}
\DeclareHookRule{env/table/begin}{lx-kao}{before}{kao}"
    );
  }
  InputDefinitions!("kao", noltxml => true, extension => Some(Cow::Borrowed("sty")));
});
