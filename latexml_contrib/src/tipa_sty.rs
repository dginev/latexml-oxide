use latexml_package::prelude::*;

LoadDefinitions!({
  // The raw tipa.sty: its shortcuts `\* \; \: \! \|`, `\s`, the `safe` option and the IPA environment; t3enc.def
  // and t3_fontmap.rs give its T3 glyphs.
  InputDefinitions!("tipa", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // tipa.sty internally calls `\RequirePackage[T3,\f@encoding]{fontenc}` to
  // pull in the T3 encoding definitions (`t3enc.def`), which is what
  // defines `\textrhookrevepsilon` / `\textbaru` / etc IPA symbols. Our
  // fontenc binding's `LoadDefinitions!` body only runs once per package,
  // so the already-loaded fontenc (with [T1] options) doesn't re-process
  // options when tipa's `\RequirePackage` re-arrives. Compensate by
  // directly reading `t3enc.def` here. Driver: arXiv:1802.05444.
  InputDefinitions!("t3enc", extension => Some(Cow::Borrowed("def")));
  // Native fallback for a trimmed host (feedback_ci_trimmed_texlive): when neither tipa.sty nor t3enc.def is on disk
  // the raw loads above define nothing (~12 sandbox papers errored on `\textipa`). `\textipa` is this binding's below
  // either way, and `\tipaencoding` is `\providecommand`ed empty, so the ASCII IPA source renders instead of aborting.
  RawTeX!(r"\providecommand\tipaencoding{}");
  // tipa.sty:75 `\textipa{#1}` is `{\tipaencoding #1}`: the argument in T3, here marked as phonetic transcription,
  // the BCP 47 tag und-fonipa (IPA, language unspecified), as LaTeXML PR 2896's tipa.sty.ltxml. `\tipaencoding` is
  // digested inside the bounded argument, so a babel-fixed `\cf@encoding` still moves to T3 (tex_fonts.rs). In a
  // formula the argument reverts as the characters it printed: `\text{\textipa{S}}` is `\text{ʃ}`.
  DefConstructor!("\\lx@tipa@text{}",
  "<ltx:text xml:lang='und-fonipa' class='ltx_tipa' _noautoclose='1'>#1</ltx:text>",
  mode => "text", bounded => true,
  properties => { latexml_engine::text_box_args::text_box_properties() },
  before_digest => { follow_script_size(); },  // (tipa.sty:75 opens no box)
  reversion => sub[_whatsit, args] {
    let text = match &args[0] { Some(arg) => arg.to_string(), None => String::new() };
    Ok(Tokens!(T_OTHER!(text)))
  });
  DefMacro!("\\textipa{}", "\\lx@tipa@text{\\tipaencoding #1}");
});
