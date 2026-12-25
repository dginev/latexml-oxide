//! spectralsequences.sty (Hood Chatham): spectral-sequence diagrams.
//!
//! The package is expl3 and TikZ with a two-pass gullet of its own, which the raw load can't interpret (an error per
//! internal command and diagram; 2503.01123, 2503.08789, 2503.01690, 2503.08930), so its diagrams are not drawn.
//! `{sseqdata}` only stores one (sseqmain.code.tex:111-120): nothing is lost there. `{sseqpage}` and `\printpage`
//! (:405-408) print one: a Warning each. Their bodies are read, not digested: `\d`, `\class`, `\structline` are the
//! package's inside these alone (`\sseq@installmacros`), and the document's own or LaTeX's everywhere else
//! (2411.09223, 2206.11747, 2306.05393, 2404.18138). `{sseq}` is sseq.sty's.
use crate::prelude::*;

LoadDefinitions!({
  // spectralsequences.sty:28-41
  for package in ["tikz", "etoolbox", "xparse", "verbatim"] {
    require_package(package, RequireOptions::default())?;
  }
  RawTeX!(
    r"\usetikzlibrary{quotes,fit,positioning,intersections,backgrounds,shapes}\usepgflibrary{arrows.meta}"
  );
  DeclareOption!("draft", {});
  DeclareOption!("tooltips", {});
  ProcessOptions!();

  DefPrimitive!("\\sseqdata", {
    skip_body()?;
  });
  DefPrimitive!("\\endsseqdata", { Ok(Vec::new()) });
  DefPrimitive!("\\sseqpage", {
    skip_body()?;
    warn_undrawn("{sseqpage}");
  });
  DefPrimitive!("\\endsseqpage", { Ok(Vec::new()) });
  DefPrimitive!("\\printpage []", {
    warn_undrawn("\\printpage");
  });

  // The manual's commands outside the environments ("Global Options", "Families", "Miscellaneous Commands"): settings
  // and macros for the bodies above.
  def_macro_noop("\\sseqset{}")?;
  def_macro_noop("\\SseqErrorToWarning{}")?;
  def_macro_noop("\\SseqNewClassPattern{}{}")?;
  def_macro_noop("\\SseqNewFamily{}")?;
  def_macro_noop("\\SseqCopyPage{}{}{}")?;
  def_macro_noop("\\NewSseqCommand{}{}{}")?;
  def_macro_noop("\\DeclareSseqCommand{}{}{}")?;
  def_macro_noop("\\NewSseqGroup{}{}{}")?;
  def_macro_noop("\\DeclareSseqGroup{}{}{}")?;
  def_macro_noop("\\SseqOrientationNormal")?;
  def_macro_noop("\\SseqOrientationSideways")?;
  def_macro_noop("\\SseqOrientationToggle")?;
  def_macro_noop("\\SseqNormalizeMonomialSetVariables{}")?;
  // (their result, `\result`, is the monomial as written)
  RawTeX!(
    r"\protected\def\SseqNormalizeMonomial#1{\def\result{#1}}\let\SseqAHSSNameHandler\SseqNormalizeMonomial
\protected\def\SseqParseInt#1#2{\pgfmathtruncatemacro#1{#2}}
\long\def\SseqIfEmptyTF#1{\if\relax\detokenize{#1}\relax\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\long\def\SseqIfEmptyT#1#2{\SseqIfEmptyTF{#1}{#2}{}}\long\def\SseqIfEmptyF#1#2{\SseqIfEmptyTF{#1}{}{#2}}"
  );
});

fn warn_undrawn(command: &str) {
  Warn!(
    "unexpected",
    command,
    "A diagram of the spectralsequences package is not drawn"
  );
}

/// Reads the environment's material up to its end, which stays: the `\end` no `\begin` in it matches (the environment
/// may be begun by one of the document's own, whose end code ends it), the end command itself, or the group's `}`.
fn skip_body() -> Result<()> {
  let (begin, end) = (T_CS!("\\begin"), T_CS!("\\end"));
  let ends = [T_CS!("\\endsseqdata"), T_CS!("\\endsseqpage")];
  let (mut braces, mut environments) = (0, 0);
  while let Some(token) = read_token()? {
    braces += token.group_step();
    let at_end = if token == end {
      environments -= 1;
      environments < 0
    } else {
      braces < 0 || (environments == 0 && ends.contains(&token))
    };
    if at_end {
      unread_one(token);
      break;
    }
    environments += i32::from(token == begin);
  }
  Ok(())
}
