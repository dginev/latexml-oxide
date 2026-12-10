//! boxedeps.sty (Alun J. Carr, Nov 1995), the LaTeX wrapper of boxedeps.tex ([`super::boxedeps_tex`]): its options
//! name the drivers and the frame switches, which do nothing here, and `emulaterokicki`, which turns `\epsfbox` into
//! `\bBoxedEPSF`. Line numbers are boxedeps.sty's as math0408078 ships it.

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // :9 `\input{boxedeps.tex}`
  InputDefinitions!("boxedeps", extension => Some(Cow::Borrowed("tex")));
  // :12-51 the driver options, :54-55 `emulaterokicki`, :58-61 the frame options; the defaults (`showboxes`, :62, and
  // the driver boxedeps.cfg names or `standard`, :65-71) set nothing here, so are not read
  for (option, driver) in [
    ("epsf", "epsf"), ("textures", "Textures"), ("unixcoop", "UnixCoop"), ("niponunix", "NiponUnix"),
    ("bechtolsheim", "BechtolsheimDVITPS"), ("lis", "Lis"), ("rokicki", "Rokicki"), ("dvipsone", "DVIPSone"),
    ("dviwindow", "DVIWindow"), ("directtex", "DirectTeX"), ("cmactex", "CMacTeX"), ("oztex", "OzTeX"),
    ("oldoztex", "OldOzTeX"), ("psprint", "PSprint"), ("arbor", "Arbor"), ("clark", "Clark"), ("beebe", "Beebe"),
    ("northlake", "Northlake"), ("standard", "Standard"),
  ] {
    let setter = Tokens!(T_CS!(s!("\\Set{driver}EPSFSpecial")));
    DeclareOption!(option, setter);
  }
  DeclareOption!("epsfmulti",      "\\SetEPSFMultiSpecial");
  DeclareOption!("emulaterokicki", "\\EmulateRokicki");
  DeclareOption!("showboxes",      "\\ShowDisplacementBoxes");
  DeclareOption!("hideboxes",      "\\HideDisplacementBoxes");
  ProcessOptions!();
});
