//! boxedeps.tex (Laurent Siebenmann, 1991-1995; also shipped as `BoxedEPS.tex`, and as the 1991 `BoxedEPSF.tex`):
//! `\BoxedEPSF{<file> scaled <mils>}` sizes an EPS figure from its `%%BoundingBox` and places it by a driver
//! `\special` the author picks (`\Set<driver>EPSFSpecial`). Not in TeX Live and not in Perl LaTeXML. The user layer
//! maps onto `\includegraphics`: the scale, a forced width or height and the trims become its keys, and the driver and
//! frame switches do nothing.
//! Line numbers are boxedeps.tex's (Nov 1995, as math0408078 ships it).
//! Witnesses cond-mat0001390 (`\input BoxedEPS.tex`, `\ForceWidth`), hep-ph0401210 (`\input boxedeps`, `scaled 450`),
//! math9806089 (`\input boxedeps.tex`), math0408078 (`\usepackage[hideboxes]{boxedeps}`, its copy shipped),
//! astro-ph9707336 (`\input BoxedEPSF.tex`, its copy shipped).

use latexml_core::{
  common::dimension::fixedformat,
  definition::register::RegisterValue,
  util::image::{image_candidates, natural_display_size_pt_of_candidates},
};

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  RequirePackage!("graphicx");
  // :97-128, :543 the registers and switches the user layer sets
  RawTeX!(r"\newdimen\TT@ \newdimen\LT@ \newdimen\BT@ \newdimen\RT@
\newdimen\XSlide@ \newdimen\YSlide@
\newdimen\FigScale \newdimen\ForcedDim@@
\newtoks\EPSFDirectorytoks@
\newif\ifForcedDim@ \newif\ifForceOn@ \newif\ifForcedHeight@ \newif\ifPCT@");
  // :367-370, :563-573, :596-603, :643-644, :333-350: TeX's own state, as the file sets it
  RawTeX!(r"\def\SetDefaultEPSFScale#1{\global\def\DefaultMilScale{#1}}
\SetDefaultEPSFScale{1000}
\def\TrimTop#1{\TrimSide@{\TT@}{#1}}
\def\TrimLeft#1{\TrimSide@{\LT@}{#1}}
\def\TrimBottom#1{\TrimSide@{\BT@}{#1}}
\def\TrimRight#1{\TrimSide@{\RT@}{#1}}
\def\TrimBoundingBox#1{\TrimTop{#1}\TrimLeft{#1}\TrimBottom{#1}\TrimRight{#1}}
\def\ForceWidth#1{\ForcedDim@true\ForcedDim@@#1\ForcedHeight@false}
\def\ForceHeight#1{\ForcedDim@true\ForcedDim@@=#1\ForcedHeight@true}
\def\ForceOn{\ForceOn@true}
\def\ForceOff{\ForceOn@false\ForcedDim@false}
\def\hSlide#1{\advance\XSlide@ by #1}
\def\vSlide#1{\advance\YSlide@ by #1}
\def\EPSFxsize{\afterassignment\ForceW@\ForcedDim@@}
\def\ForceW@{\ForcedDim@true\ForcedHeight@false}
\def\EPSFysize{\afterassignment\ForceH@\ForcedDim@@}
\def\ForceH@{\ForcedDim@true\ForcedHeight@true}
\def\EmulateRokicki{\let\epsfbox\bBoxedEPSF \let\epsffile\bBoxedEPSF
  \let\epsfxsize\EPSFxsize \let\epsfysize\EPSFysize}
\def\gLinefigure[#1scaled#2]_#3{\BoxedEPSF{#3 scaled #2}}");
  // :521-532 `\SetEPSFDirectory{figs/}`: the prefix of every later file name, set in the current group
  RawTeX!(r"\def\SetEPSFDirectory#1{\edef\lx@boxedeps@dir{#1}\EPSFDirectorytoks@\expandafter{\lx@boxedeps@dir}}");
  // :552-561 `\TrimSide@`: a trim reading `<n>pct` is a percentage of the figure's side, else a length. `\IN@`,
  // `\SPLIT@` and `\TTILPS@` take the trim and the percentage as delimited arguments, so `\TrimLeft{{1pct}}` is 1pct.
  DefMacro!("\\TrimSide@{}{}", sub[(side, amount)] {
    Ok(match split_at_text(delimited_argument(amount.unlist_ref()), "pct") {
      Some((percent, _)) => {
        let mut out = TokenizeInternal!("\\PCT@true\\advance").unlist();
        out.extend(side.unlist());
        out.extend(TokenizeInternal!(" by ").unlist());
        out.extend_from_slice(delimited_argument(&percent));
        out.extend(TokenizeInternal!("pt\\relax").unlist());
        Tokens::new(out)
      },
      None => {
        let mut out = vec![T_CS!("\\advance")];
        out.extend(side.unlist());
        out.extend(TokenizeInternal!(" by ").unlist());
        out.extend(amount.unlist());
        out.push(T_CS!("\\relax"));
        Tokens::new(out)
      },
    })
  });
  // :289-313, :352-365 `\cBoxedEPSF{<file> scaled <mils>}`: an argument without ` scaled` gets
  // ` scaled\DefaultMilScale`, then the name is all before the first `scaled`; `\FigScale=<the rest>pt` in a group.
  DefMacro!("\\cBoxedEPSF{}", sub[(spec)] {
    let mut tokens = spec.unlist();
    if split_at_text(&tokens, " scaled").is_none() {
      tokens.push(T_SPACE!());
      tokens.extend(TokenizeInternal!("scaled\\DefaultMilScale").unlist());
    }
    let (name, scale) = split_at_text(&tokens, "scaled").unwrap_or_default();
    let mut out = TokenizeInternal!("\\leavevmode\\begingroup\\FigScale=").unlist();
    out.extend(scale);
    out.extend(TokenizeInternal!(" pt\\relax\\lx@boxedeps@graphic").unlist());
    out.push(T_BEGIN!());
    out.extend(name);
    out.push(T_END!());
    out.extend(TokenizeInternal!("\\endgroup").unlist());
    Ok(Tokens::new(out))
  });
  // :315-338 the top- and bottom-aligned forms differ from the centred one only in the box's vertical placement
  Let!("\\tBoxedEPSF", "\\cBoxedEPSF");
  Let!("\\bBoxedEPSF", "\\cBoxedEPSF");
  Let!("\\BoxedEPSF",  "\\cBoxedEPSF");
  Let!("\\BoxedArt",   "\\BoxedEPSF");
  Let!("\\EPSFbox",    "\\bBoxedEPSF");
  Let!("\\EPSFfile",   "\\bBoxedEPSF");
  // The figure as `\includegraphics`'s keys: a forced width or height (:605-627, which replaces the scale), else the
  // scale in thousandths; the trims of the source's sides (:585-590) as `trim`. boxedeps never clips (:268-272
  // `\Scrunched`), but the HTML shows only the trimmed window: post crops every trim (util/image.rs:666, as Perl
  // Util/Image.pm:180-185 does). Then the per-figure state is reset as `\ScaleFigDims@` and `\CleanRegisters@` do
  // (:627, :659).
  DefMacro!("\\lx@boxedeps@graphic{}", sub[(name)] {
    let dimen = |register: &str| match lookup_register(register, Vec::new()) {
      Ok(Some(RegisterValue::Dimension(d))) => d.value_of() as f64,
      _ => 0.0,
    };
    let is_true = |switch: &str| x_equals(&T_CS!(switch), &T_CS!("\\iftrue"));
    let directory = match lookup_register("\\EPSFDirectorytoks@", Vec::new()) {
      Ok(Some(RegisterValue::Tokens(tokens))) => tokens.unlist(),
      _ => Vec::new(),
    };
    let mut file = trim_spaces(directory);
    file.extend(trim_spaces(name.unlist()));
    let forced = is_true("\\ifForcedDim@").then(|| (is_true("\\ifForcedHeight@"), dimen("\\ForcedDim@@")));
    // (boxedeps.tex reads no `\setkeys{Gin}`)
    let mut options = vec!["width=!".to_string(), "height=!".to_string()];
    // The scale a forced size implies, when the window leaves the source on the forced axis
    let mut forced_scale = None;
    let mut trims = ["\\LT@", "\\BT@", "\\RT@", "\\TT@"].map(dimen);
    if trims.iter().any(|trim| *trim != 0.0) {
      if is_true("\\ifPCT@") {
        // (:577-583 scales a percentage by the bounding box TeX reads from the file; `trim` takes lengths only)
        Warn!("unexpected", "\\BoxedEPSF",
          "boxedeps trims by percentage (\\TrimLeft{10pct}) are not applied; the figure is shown untrimmed");
      } else {
        // :645-653 `\hSlide`/`\vSlide` move the ink against the box by a length of the page, so the source's window
        // moves by that over the scale (hep-ex9412002 Fig. 1). A forced size's scale needs the bounding box (:615-619).
        let slide = (dimen("\\XSlide@"), dimen("\\YSlide@"));
        let forced_axis = forced.map(|(height, _)| if height { [1, 3] } else { [0, 2] });
        let off_source = |trims: &[f64; 4]| forced_axis.is_some_and(|axis| axis.iter().any(|&side| trims[side] < 0.0));
        let scale = if slide != (0.0, 0.0) || off_source(&trims) {
          match forced {
            None => Some(dimen("\\FigScale") / (1000.0 * 65536.0)),
            Some((height, size)) => {
              let candidates = image_candidates(&Tokens::new(file.clone()).to_string());
              natural_display_size_pt_of_candidates(&candidates, &lookup_string("SOURCEDIRECTORY")).map(|(w, h)| {
                let [left, bottom, right, top] = trims;
                let side = if height { h * 65536.0 - top - bottom } else { w * 65536.0 - left - right };
                size / side
              })
            },
          }
        } else {
          None
        };
        if let Some(scale) = scale.filter(|scale| scale.is_finite() && *scale > 0.0) {
          let (x, y) = (slide.0 / scale, slide.1 / scale);
          trims = [trims[0] - x, trims[1] + y, trims[2] + x, trims[3] - y];
          // A window past the source's edge is blank box in TeX, but the HTML crop stops at the edge and a forced
          // size would stretch what is left: there the window stops at the edge and the figure takes TeX's scale.
          if let Some(axis) = forced_axis.filter(|_| off_source(&trims)) {
            for side in axis {
              trims[side] = trims[side].max(0.0);
            }
            forced_scale = Some(scale);
          }
        }
        let trims = trims.map(|trim| Dimension::new(trim.round() as i64).to_attribute());
        options.push(s!("trim={}", trims.join(" ")));
      }
    }
    if let Some(scale) = forced_scale {
      // (:605-614 `\CalculateFigScale@`; printed as `\Real` prints it, :214-218)
      options.push(s!("scale={}", fixedformat((scale * 65536.0).round() as i64, None)));
    } else if let Some((height, size)) = forced {
      let key = if height { "height" } else { "width" };
      options.push(s!("{key}={}", Dimension::new(size as i64).to_attribute()));
    } else {
      let scale = dimen("\\FigScale");
      if scale != 1000.0 * 65536.0 {
        options.push(s!("scale={}", scale / (1000.0 * 65536.0)));
      }
    }
    // (graphicx's body, `\Gin@i`'s: `\includegraphics` reads its `[`s by `\@ifnextchar`, which plain TeX lacks)
    let mut out = vec![T_CS!("\\lx@Gin@include"), T_OTHER!("[")];
    out.extend(ExplodeText!(options.join(",")));
    out.extend([T_OTHER!("]"), T_BEGIN!()]);
    out.extend(file);
    out.push(T_END!());
    out.extend(TokenizeInternal!("\\lx@boxedeps@clean").unlist());
    Ok(Tokens::new(out))
  });
  RawTeX!(r"\def\lx@boxedeps@clean{\ifForceOn@\else\global\ForcedDim@false\fi
  \global\XSlide@\z@\global\YSlide@\z@\global\TT@\z@\global\LT@\z@\global\BT@\z@\global\RT@\z@\global\PCT@false}");
  // :714-1009 the driver `\special`s, :635-639 the frames drawn round each figure, :151-155 the `epsf.lst` log:
  // nothing in the output. (:799 spells `\SetBechtolsheimDVI` with the parameter text `2PSEPSFSSpecial`.)
  for driver in [
    "Textures", "UnixCoop", "NiponUnix", "BechtolsheimDVITPS", "Lis", "Rokicki", "InlineRokicki", "epsf", "DirectTeX",
    "CMacTeX", "OzTeX", "OldOzTeX", "PSprint", "Arbor", "Clark", "DVIPSONE", "DVIPSone", "DVIWindow", "Beebe",
    "DVIALW", "Northlake", "Standard",
  ] {
    def_primitive_noop(&s!("\\Set{driver}EPSFSpecial"))?;
  }
  def_primitive_noop("\\SetEPSFMultiSpecial")?;
  RawTeX!(r"\def\SetBechtolsheimDVI2PSEPSFSSpecial{}");
  for switch in [
    "\\HideDisplacementBoxes", "\\ShowDisplacementBoxes", "\\HideFigureFrames", "\\ShowFigureFrames",
    "\\noArtList", "\\noEPSFList", "\\noArtReports", "\\noEPSFReports",
  ] {
    def_primitive_noop(switch)?;
  }
});

/// Split `tokens` at the first run of character tokens spelling `text`, as boxedeps.tex's `\IN@`/`\SPLIT@`
/// (:160-171) find a delimiter in an unexpanded argument: the tokens before it and after it. A token matches by
/// catcode and character as a delimiter does (tex.web:8029 `cur_tok=info(r)`): a space is any space token, also an end
/// of line (q-alg9610033 `\tBoxedEPSF{step2.eps⏎scaled 400 }`), a letter a letter.
fn split_at_text(tokens: &[Token], text: &str) -> Option<(Vec<Token>, Vec<Token>)> {
  let needle: Vec<char> = text.chars().collect();
  let matches = |token: &Token, ch: char| match ch {
    ' ' => token.get_catcode() == Catcode::SPACE,
    _ => {
      let catcode = if ch.is_ascii_alphabetic() {
        Catcode::LETTER
      } else {
        Catcode::OTHER
      };
      token.get_catcode() == catcode && token.with_str(|s| s.chars().eq(std::iter::once(ch)))
    },
  };
  // A delimiter is never matched inside a `{…}` group (tex.web §392-399 absorbs the group whole): a match starts at
  // depth 0 only, and the needle has no braces.
  let mut depth = 0usize;
  let at = tokens.windows(needle.len()).position(|window| {
    let found = depth == 0
      && window
        .iter()
        .zip(&needle)
        .all(|(token, ch)| matches(token, *ch));
    match window[0].get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    found
  })?;
  Some((tokens[..at].to_vec(), tokens[at + needle.len()..].to_vec()))
}

/// `tokens` as a delimited macro argument reads them: one `{…}` group around the whole is stripped (tex.web §400).
fn delimited_argument(tokens: &[Token]) -> &[Token] {
  let mut depth = 0usize;
  for (at, token) in tokens.iter().enumerate() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth = depth.saturating_sub(1);
        if depth == 0 {
          return if at > 0 && at + 1 == tokens.len() && tokens[0].get_catcode() == Catcode::BEGIN {
            &tokens[1..at]
          } else {
            tokens
          };
        }
      },
      _ if depth == 0 => return tokens,
      _ => {},
    }
  }
  tokens
}

/// `tokens` without its leading and trailing spaces (boxedeps.tex :193-200 `\Trim@` of the name and the directory).
fn trim_spaces(tokens: Vec<Token>) -> Vec<Token> {
  let is_space = |token: &Token| token.get_catcode() == Catcode::SPACE;
  let start = tokens
    .iter()
    .position(|t| !is_space(t))
    .unwrap_or(tokens.len());
  let end = tokens
    .iter()
    .rposition(|t| !is_space(t))
    .map_or(start, |at| at + 1);
  tokens[start..end].to_vec()
}
