use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: amsproc.cls.ltxml — AMS proceedings article class
  // amsart.cls:58-60 (amsproc.cls, amsbook.cls alike): `\@classname` is the file that loaded this class, the top
  // of `\@currnamestack` (`\@pushfilename` prepends the loader, latex.ltx). Under a class that `\LoadClass`es it,
  // that is the loading class's name (quantumdust.cls:278-286 `\ClassWarning{\@classname}`, 2606.20943); loaded by
  // `\documentclass`, that entry is empty and the class names itself. Read here, in the class's own load, not in a file it loads.
  RawTeX!(r"\def\@tempa#1#2\@nil{\edef\@classname{#1}}
\expandafter\@tempa\@currnamestack{}{}{}\@nil
\ifx\@classname\@empty \edef\@classname{\@currname}\fi");
  // LoadClass('ams_core', withoptions => 1);
  LoadClass!("ams_core", withoptions => true);
  // amsproc.cls:229-230: the class's own indent, 18pt (amsart.cls:251's 12pt is ams_core's).
  RawTeX!(r"\normalparindent=18pt \parindent=\normalparindent");
  // amsproc.cls:1454 (amsbook.cls:1467): theorem heads in small capitals, amsart's are bold
  RawTeX!(r"\def\lx@ams@class@headfont{\scshape}");
  // amsproc.cls:986, amsart's `\mdseries` (amsart.cls:1049)
  RawTeX!(r"\let\@secnumfont\@empty");
});
