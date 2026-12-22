use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: tikz.sty.ltxml (57 lines)
  // TODO: Full port requires InputDefinitions("tikz", noltxml => true) which loads
  // the raw TeX tikz package. Also needs:
  // 1. \use@@tikzlibrary{} — DefPrimitive that loads tikzlibrary*.code.tex files
  // 2. \tikzcdset — redirect to pgfqkeys
  // 3. pgf infrastructure (pgfsys-latexml.def)
  //
  // Perl source: LaTeXML/lib/LaTeXML/Package/tikz.sty.ltxml
  // TikZ documents generate many warnings from unported pgf primitives.
  // Increase MAX_ERRORS to allow processing to complete.
  AssignValue!("MAX_ERRORS" => Stored::Int(1000));
  // TikZ healthily expands to 100M+ tokens (measured: 1805.03265 tikz-cd ~155M),
  // far above the default 20M cycle-guard floor — lift it so the healthy stream
  // skips the per-token loop-fingerprint cost. 20G token_limit stays the hard
  // backstop; reset per-conversion in initialize_gullet. (tikz also loads pgf,
  // which raises the same floor — the setter only ever raises, so this is idempotent.)
  raise_cycle_guard_activate(CYCLE_GUARD_ACTIVATE_GRAPHICS);

  DefMacro!("\\pgfmathresult", "0.0");
  DefMacro!("\\tikz@align@temp", "\\pgfmathresult");
  // tikz.code.tex:1412-1414 initializes \tikzparentanchor and \tikzchildanchor to
  // \pgfutil@empty, while \tikzparentnode and \tikzchildnode are set dynamically in
  // \tikz@children@collected (tikz.code.tex:4591) and \tikz@childnode (tikz.code.tex:4664).
  // Provide fallback definitions so keys or styles evaluated outside an active child scope
  // do not trigger undefined CS errors.
  DefMacro!("\\tikzparentnode", "tikzparentnode");
  DefMacro!("\\tikzchildnode", "tikzchildnode");
  InputDefinitions!("tikz", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // An `align=` node's lines stay the SVG matrix (tikz.code.tex:4253), though its text has TeX's `\halign` back
  // (`\lxSVG@uninstallcommands`; OXIDIZED_DESIGN_DIVERGENCES #1167).
  if !substitute_in_macro("\\tikz@align@end@check", "\\halign", "\\lxSVG@halign")? {
    Info!("unexpected", "\\tikz@align@end@check", "No \\halign in tikz's align= line code; its lines are a tabular");
  }
  // `\path`, `\node`, `\draw`, … exist only inside a `tikzpicture` (tikz.code.tex:1730 `\tikz@installcommands`): the
  // `\maketitle` replay gate reads a `tikzpicture` in a class's title body as one unit
  // (sect05.rs `defined_environment_span`; uantwerpenletter.cls:285-292).
  AssignValue!("replay_gate_scoped_vocabulary:tikzpicture" => true, Some(Scope::Global));
  // latex-lab-testphase-tikz.sty:228-260 (loaded by every `\DocumentMetadata`
  // through latex-lab-testphase-latest.sty:39-58) adds the accessibility keys
  // `alt`, `actualtext`, `artifact`, `tagging-setup` to `/tikz` from the
  // `package/tikz/after` hook. Their socket plugs write PDF structure (a
  // Figure/Span with the purified text); the XML has no slot for it yet, so
  // the values are only recorded (`\lx@tikz@alt`/`\lx@tikz@actualtext`).
  // Witness: tagpdf manual (`\begin{tikzpicture}[alt={…}]` ×9 "I do not know
  // the key '/tikz/alt'"). Gated like the real chain on `\DocumentMetadata`.
  // (the meaning, not a call: before the 2022-06-01 release the name is the document's own, or undefined)
  if lookup_meaning(&T_CS!("\\IfDocumentMetadataTF")) == lookup_meaning(&T_CS!("\\@firstoftwo")) {
    RawTeX!(r"\tikzset{
    alt/.code={\def\lx@tikz@alt{#1}},
    actualtext/.code={\def\lx@tikz@actualtext{#1}},
    artifact/.code={},
    tagging-setup/.code={}}");
  }
  // Perl L35-52: \use@@tikzlibrary — loads tikz/pgf library files
  // Makes sure libraries are loaded as definitions (InputDefinitions) rather than
  // content, with catcode management for | character.
  DefPrimitive!("\\use@@tikzlibrary{}", sub[(libs)] {
    let mut libs_str = do_expand(libs)?.to_string();
    // tikzlibrarycd.code.tex checks for `decorations.pathmorphing`
    // and `decorations.markings` @loaded flags at squiggly/markings
    // arrow expansion time and emits a vendor PackageError if they're
    // missing. arXiv's local pdflatex compiles these papers cleanly
    // because the libraries are autoloaded by pdftex's TikZ; mirror
    // by injecting both as deps whenever the cd library is requested.
    // Papers commonly use `\usetikzlibrary{cd}` directly (without
    // `\usepackage{tikz-cd}`), so the tikz_cd_sty binding never runs.
    // Witness 2306.03232 (squiggly), 2308.06778 (markings).
    if libs_str.split(',').any(|s| s.trim() == "cd") {
      libs_str = s!("decorations.pathmorphing,decorations.markings,{libs_str}");
    }
    for lib in libs_str.split(',') {
      let lib = lib.trim();
      if lib.is_empty() {
        continue;
      }
      let loaded_cs = T_CS!(s!("\\tikz@library@{lib}@loaded"));
      if lookup_definition(&loaded_cs)?.is_some() {
        continue; // already loaded
      }
      Info!("tikz", lib, &s!("TIKZ LIBRARY {lib}"));
      Let!(loaded_cs.clone(), T_CS!("\\pgfutil@empty"));
      // Save and set catcode for | to OTHER (Perl L42-50)
      let bar_cc = lookup_catcode('|');
      assign_catcode('|', Catcode::OTHER, None);
      // Try tikzlibrary*.code.tex first, then pgflibrary*.code.tex
      let tikz_name = s!("tikzlibrary{lib}.code");
      let pgf_name = s!("pgflibrary{lib}.code");
      let tikz_opts = NewDefault!(InputDefinitionOptions,
        noerror => true, extension => Some(Cow::Borrowed("tex")));
      let pgf_opts = NewDefault!(InputDefinitionOptions,
        noerror => true, extension => Some(Cow::Borrowed("tex")));
      if input_definitions(&tikz_name, tikz_opts).is_err()
        && input_definitions(&pgf_name, pgf_opts).is_err() {
          Warn!("missing_file", lib,
            &s!("Can't find tikz library '{}' (neither pgf nor tikz). Anticipate undefined macros.", lib));
        }
      // Restore catcode for |
      if let Some(cc) = bar_cc {
        assign_catcode('|', cc, None);
      }
    }
    Ok(Vec::new())
  });

  DefMacro!("\\tikzcdset", "\\pgfqkeys{/tikz/commutative diagrams}");
});
