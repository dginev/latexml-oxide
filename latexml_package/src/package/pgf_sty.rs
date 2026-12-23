use latexml_core::common::color::Color;

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: pgf.sty.ltxml (54 lines)
  // pgf/tikz expand 100M+ tokens on real documents (measured: math0402448
  // ~100M, 1805.03265 ~155M), far above the default 20M cycle-guard floor — so
  // a healthy pgf stream would otherwise pay the per-token loop-fingerprint cost
  // for >100M tokens. Lift the floor for this engine; the 20G token_limit
  // remains the hard runaway backstop. (Reset per-conversion in initialize_gullet.)
  raise_cycle_guard_activate(CYCLE_GUARD_ACTIVATE_GRAPHICS);
  DefMacro!("\\pgfsysdriver", "pgfsys-latexml.def");
  // Pre-announce the driver binding so find_file discovers it.
  // Perl's FindFile finds pgfsys-latexml.def.ltxml on disk; in Rust, the binding
  // exists only in the dispatcher, so we flag it for find_file.
  assign_value("pgfsys-latexml.def_binding_available", true, Some(Scope::Global));
  // IMPORTANT: Let pgfutil@IfFileExists BEFORE loading raw pgf.
  // Raw TeX pgfutil-common.tex defines \pgfutil@IfFileExists using \openin (disk only).
  // Perl overrides it with \IfFileExists which uses FindFile (checks bindings too).
  // We must do the same before pgfsys.code.tex tries to find the driver file.
  Let!("\\pgfutil@IfFileExists", "\\IfFileExists");
  InputDefinitions!("pgf", noltxml => true, extension => Some(Cow::Borrowed("sty")));

  // Perl L35-38: pgfsetcolor integration — merge font color from pgfstrokecolor
  Let!("\\pgfsetcolor@orig", "\\pgfsetcolor");
  DefMacro!("\\pgfsetcolor{}", "\\pgfsetcolor@orig{#1}\\lxSVG@set@color");
  DefPrimitive!("\\lxSVG@set@color", {
    // Perl: MergeFont(color => LookupValue('color_pgfstrokecolor'));
    if let Some(Stored::String(color_str)) = lookup_value("color_pgfstrokecolor") {
      let cs = to_string(color_str);
      if let Some(color) = Color::from_stored(&cs) {
        MergeFont!(color => color);
      }
    }
  });

  // Perl L41-43: XC@mcolor integration
  RawTeX!("\\ifx\\XC@mcolor\\relax\\let\\XC@mcolor\\@empty\\fi");
  AddToMacro!("\\XC@mcolor", "\\pgfsetcolor{.}");

  // A picture saves `\setlength` and puts `\pgf@setlength`, which calls the saved one, in its place
  // (pgfcorescopes.code.tex:311-317). In a picture an earlier error left open (2607.05393, 2409.20267, 2610.20317) that
  // would save `\pgf@setlength` itself, an endless call: the originals come back first, as at :749-753.
  RawTeX!(r"\ifdefined\pgf@picture\expandafter\def\expandafter\pgf@picture\expandafter{\expandafter\lxSVG@originallengths\pgf@picture}\fi");
  DefMacro!("\\lxSVG@originallengths",
    r"\ifx\setlength\pgf@setlength\let\setlength\pgf@setlengthorig\fi\ifx\addtolength\pgf@addtolength\let\addtolength\pgf@addtolengthorig\fi\ifx\selectfont\pgf@selectfont\let\selectfont\pgf@selectfontorig\fi");

  // Stub for tikz externalize library: \beginpgfgraphicnamed{name}...\endpgfgraphicnamed
  // In LaTeX, this checks if the graphic should be externalized. We just process inline.
  def_macro_noop("\\beginpgfgraphicnamed{}")?;
  def_macro_noop("\\endpgfgraphicnamed")?;

  // pgfcorelayers.code.tex: \pgfsetlayers passes its argument unexpanded to \pgf@dosetlayer,
  // matching delimited argument `#1,#2,\relax`. When a package (e.g. pgf-PeriodicTable:
  // \pgfsetlayers{\@pgfPT@layers}) passes a macro containing the comma-list, raw TeX's
  // \romannumeral expansion trick in \pgfutil@trimspaces relies on integer scanning expansion.
  // In latexml-oxide, expanding #1 under \expanded ensures \pgf@dosetlayer sees the comma-delimited
  // tokens, correctly building \pgf@layerlist and preventing "layer not part of the layer list"
  // and \setbox undefined box register floods (WITNESS: pgf-PeriodicTableManual).
  RawTeX!(
    r"\def\pgfsetlayers#1{\let\pgf@layerlist\pgfutil@empty\expandafter\pgf@dosetlayer\expanded{#1},,\relax}"
  );


  // Perl L46-48: wrap pgfpicture/endpgfpicture with lxSVG@picture; text leaving a picture takes TeX's `\halign` back
  // (`\lxSVG@uninstallcommands`, appended as pgfplots appends to `\pgfinterruptpicture`).
  at_begin_document(TokenizeInternal!(
    r"\expandafter\def\expandafter\pgfpicture\expandafter{\expandafter\lxSVG@picture\pgfpicture}\expandafter\def\expandafter\endpgfpicture\expandafter{\endpgfpicture\endlxSVG@picture}\expandafter\def\expandafter\pgfinterruptpicture\expandafter{\pgfinterruptpicture\lxSVG@uninstallcommands}"
  ))?;
});
