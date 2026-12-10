//! epsbox.sty 1.5 (Kusumi, Kazama, Isozaki; May 1992), the ASCII JTeX figure macros: `\epsfile{file=…,<keys>}`,
//! `\psbox[<keys>]{<file>}` and `\postscriptbox{<w>}{<h>}{<file>}`, in no TeX Live and with no Perl binding. The
//! original places its figure by a jdvi2kps `\special{postscriptbox…}` (:292), which no PDF or HTML reader takes, so
//! every figure is graphicx's `<ltx:graphics>` here, at the size epsbox computes; a copy the paper ships is read after
//! the binding and overrides none of its commands (FIDELITY_CHARTER §5; author_files.rs `AUTHOR_FILE_STAND_INS`).
//! Line numbers are epsbox.sty 1.5's, as 1007.4418 ships it. Witnesses cond-mat0409673, cond-mat9906231 (revtex
//! option), cond-mat9807340 (jpsj option), astro-ph0001273 (`\psbox[height=…]`), 0710.5209 (`\usepackage`).
use latexml_package::prelude::*;

LoadDefinitions!({
  RequirePackage!("graphicx");
  // :34-56 the registers and switches; :58-86 one setter per key (an unknown key is `\relax`, its value typeset, as
  // in TeX); :90-108 the reading of the key list; :189-244 the size from the keys and the bounding box
  RawTeX!(
    r"\newdimen\@darg
\newdimen\eps@xdim\newdimen\eps@ydim
\newdimen\eps@width\newdimen\eps@height
\newdimen\eps@tempdima\newdimen\eps@tempdimb
\newcount\eps@cnta\newcount\eps@cntb\newcount\eps@cntc\newcount\eps@cntd
\newif\if@height\newif\if@width\newif\if@aspect\newif\ifno@bb\newif\ifno@psfile
\def\@setpsfile#1{\def\@psfile{#1}}
\def\@setpsheight#1{\@heighttrue\eps@height=#1\relax}
\def\@setpswidth#1{\@widthtrue\eps@width=#1\relax}
\def\@setpsscale#1{\edef\@pshscale{#1}\edef\@psvscale{#1}}
\def\@setpshscale#1{\edef\@pshscale{#1}}
\def\@setpsvscale#1{\edef\@psvscale{#1}}
\def\@setpsaspect#1{\@aspecttrue\edef\@psaspect{#1}}
\def\@setparms#1=#2,{\@nameuse{@setps#1}{#2}}
\def\ps@init@parms{\@heightfalse\@widthfalse\@aspectfalse\no@bbfalse
\def\@psbbllx{}\def\@psbblly{}\def\@psbburx{}\def\@psbbury{}%
\def\@psheight{}\def\@pswidth{}\def\@pshscale{1}\def\@psvscale{1}\def\@psfile{}\def\@sc{}}
\def\parse@ps@parms#1{\@for\@epsfile:=#1\do{\expandafter\@setparms\@epsfile,}}
\def\get@quotient#1#2{\eps@cnta=#1\eps@cntb=#2\eps@cntc=\eps@cnta
\divide\eps@cntc by\eps@cntb\edef\eps@quotient{\the\eps@cntc.}\eps@cntd=5
\loop\multiply\eps@cntc\eps@cntb\advance\eps@cnta -\eps@cntc\multiply\eps@cnta by 10
\eps@cntc\eps@cnta\divide\eps@cntc by \eps@cntb\edef\eps@quotient{\eps@quotient\the\eps@cntc}%
\advance\eps@cntd by -1 \ifnum\eps@cntd>0 \repeat}
\def\compute@wfromh{\if@aspect\eps@width=\@psaspect\eps@height\@aspectfalse
\else\get@quotient{\number\eps@xdim}{\number\eps@ydim}\eps@width=\eps@quotient\eps@height\fi}
\def\compute@hfromw{\if@aspect\eps@tempdima=1pt\eps@tempdimb=\@psaspect pt\relax
\get@quotient{\number\eps@tempdima}{\number\eps@tempdimb}\@aspectfalse
\else\get@quotient{\number\eps@ydim}{\number\eps@xdim}\fi\eps@height=\eps@quotient\eps@width}
\def\compute@handw{\if@height\if@width\else\compute@wfromh\fi
\else\if@width\compute@hfromw\else\eps@width=\eps@xdim\eps@height=\eps@ydim\fi\fi
\eps@width=\@pshscale\eps@width\eps@height=\@psvscale\eps@height}"
  );
  // :263-294 `\postscriptbox{<w>}{<h>}{<file>}` and `(<w>,<h>){<file>}` in `\unitlength`s: a box of that size
  RawTeX!(
    r"\def\postscriptbox{\@ifnextchar({\@postscriptpicbox}{\@postscriptbox}}
\def\@postscriptpicbox(#1,#2)#3{\@postscriptbox{#1\unitlength}{#2\unitlength}{#3}}
\def\@postscriptbox#1#2#3{\eps@xdim=#1\relax\eps@ydim=#2\relax
\lx@epsbox@graphic{width=\the\eps@xdim,height=\the\eps@ydim}{#3}}
\def\lx@epsbox@graphic#1#2{\edef\lx@epsbox@keys{#1}\expandafter\lx@epsbox@include\expandafter{\lx@epsbox@keys}{#2}}
\def\lx@epsbox@include#1#2{\lx@Gin@include[#1]{#2}}"
  );
  // :303-306 the draft switch: TeX frames the file name; here it sets a flag nothing reads, so the figure shows, as
  // Perl's epsfig makes `\psdraft` a no-op (epsfig.sty.ltxml:62)
  RawTeX!(
    r"\newif\if@psdraft
\let\psdraft=\@psdrafttrue
\let\psfull=\@psdraftfalse
\psfull"
  );
  // :314-324 `\epsfile{<keys>}`, :343-345 `\psbox[<keys>]{<file>}` (default `[scale=1]`)
  RawTeX!(
    r"\def\epsfile#1{\ps@init@parms\parse@ps@parms{#1}\lx@epsbox@sizes}
\def\@psbox[#1]#2{\epsfile{file=#2,#1}}
\def\psbox{\@ifnextchar[ {\@psbox}{\@psbox[scale=1]}}"
  );
  // :153-185, :250-255 `\compute@sizes`, the bounding box read from the file, then the size: here graphicx's keys. A
  // size the keys alone fix (`width` and `height`, or one with `aspect`, :205-227) is the size :229-244 computes; one
  // size, or none, scaled alike in both directions is graphicx's (its aspect is the bounding box's, as at :211, :224);
  // only `hscale` unlike `vscale` reads the bounding box (the file's natural size), the box at :238-243.
  DefMacro!("\\lx@epsbox@sizes", sub[_args] {
    let set = |name: &str| if_condition(&T_CS!(name)).map(|v| v == Some(true));
    let (width, height, aspect) = (set("\\if@width")?, set("\\if@height")?, set("\\if@aspect")?);
    let expanded = |name: &str| -> Result<String> {
      Ok(Expand!(Tokens!(T_CS!(name))).to_string().trim().to_string())
    };
    let (hscale, vscale) = (expanded("\\@pshscale")?, expanded("\\@psvscale")?);
    let alike = hscale == vscale
      || matches!((hscale.parse::<f64>(), vscale.parse::<f64>()), (Ok(h), Ok(v)) if h == v);
    let both = r"\compute@handw\lx@epsbox@graphic{width=\the\eps@width,height=\the\eps@height}";
    let tex = if (width && height) || ((width || height) && aspect) {
      both.to_string()
    } else if !alike && let Some((w, h)) = natural_size(&expanded("\\@psfile")?) {
      s!(r"\eps@xdim={w}pt\eps@ydim={h}pt{both}")
    } else if width {
      r"\eps@width=\@pshscale\eps@width\lx@epsbox@graphic{width=\the\eps@width}".to_string()
    } else if height {
      r"\eps@height=\@psvscale\eps@height\lx@epsbox@graphic{height=\the\eps@height}".to_string()
    } else if hscale.parse::<f64>().is_ok_and(|scale| scale == 1.0) {
      r"\lx@epsbox@graphic{}".to_string()
    } else {
      r"\lx@epsbox@graphic{scale=\@pshscale}".to_string()
    };
    let mut out = mouth::tokenize_internal(TeXString::assembled(tex)).unlist();
    out.extend([T_BEGIN!(), T_CS!("\\@psfile"), T_END!()]);
    Ok(Tokens::new(out))
  });
});

/// The natural size in pt of the graphic `file` names, as graphicx finds it (the candidates of its name, in the
/// document's directory): an EPS file's `%%BoundingBox`, as epsbox's `\bb@search` reads it (:115-149).
fn natural_size(file: &str) -> Option<(f64, f64)> {
  let candidates = util::image::image_candidates(file.trim());
  util::image::natural_display_size_pt_of_candidates(&candidates, &lookup_string("SOURCEDIRECTORY"))
}
