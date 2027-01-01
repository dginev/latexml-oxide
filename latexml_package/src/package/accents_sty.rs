use crate::{package::amsmath_sty, prelude::*};

LoadDefinitions!({
  DefMath!("\\ring{}", "\u{030A}", operator_role => "OVERACCENT", mathcode => 0x7017);

  DefMacro!("\\lx@acc@size", "\\scriptstyle");

  DefMacro!("\\accentset{}{}", "\\lx@overaccentset{#1}{#2}");
  DefConstructor!("\\lx@overaccentset ScriptStyle {}",
    "<ltx:XMApp><ltx:XMWrap role='OVERACCENT'>#1</ltx:XMWrap><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>",
    sizer => "#1",
    alias => "\\accentset");

  DefMath!("\\dddot{}", "\u{02D9}\u{02D9}\u{02D9}", operator_role => "OVERACCENT");
  DefMath!("\\ddddot{}", "\u{02D9}\u{02D9}\u{02D9}\u{02D9}", operator_role => "OVERACCENT");

  // Perl: \lx@if@isaccent{thing}{true}{false}
  // Checks if thing is a single token whose definition has exactly 1 parameter, or an amsmath accent: `\hat` is
  // `\protect \hat␣` (amsmath.sty:758), its argument read by `\hat␣`'s `\mathaccentV` (1411.6913, 1905.08268, 2203.08591).
  DefMacro!("\\lx@if@isaccent{}{}{}", sub[(thing, true_branch, false_branch)] {
    let toks = thing.unlist();
    let mut definition = match toks.as_slice() {
      [token] => lookup_definition(token)?,
      _ => None,
    };
    if let Some(inner) = definition.as_deref().and_then(amsmath_sty::robust_wrapper_target) {
      definition = lookup_definition(&inner)?;
    }
    let is_accent = definition
      .is_some_and(|defn| defn.get_num_args() == 1 || amsmath_sty::awaits_its_accentee(&*defn));
    if is_accent {
      Ok(true_branch)
    } else {
      Ok(false_branch)
    }
  });

  // Perl: \underaccent{acc}{base} — checks if acc is an accent command. A non-accent is set as accents.sty:206-213
  // `\cc@uaccentset` does, `\hbox{$…\scriptscriptstyle#1$}`: math in a box of its own, where an author's `$` is text
  // (`\underaccent{$\text{.}$}{x}`, the rc_struct3 E1 sample; KNOWN_PERL_ERRORS #907) — tex_math.rs
  // `\lx@math@in@hbox@group`. Guard `perfect_kernel_batch69c::dollar_in_proof_and_accents_hbox_math_is_text`.
  DefMacro!(
    "\\underaccent{}{}",
    "\\lx@if@isaccent{#1}{\\lx@converttounder{#1}{#2}{#1{#2}}}{\\lx@underaccentset{\\lx@math@in@hbox@group{#1}}{#2}}"
  );

  DefConstructor!("\\lx@underaccentset ScriptStyle {}",
    "<ltx:XMApp><ltx:XMWrap role='UNDERACCENT'>#1</ltx:XMWrap><ltx:XMArg>#2</ltx:XMArg></ltx:XMApp>",
    sizer => "#1",
    alias => "\\underaccent");

  // Perl: \lx@converttounder Undigested Undigested {}
  // Absorbs #3 (which is #1{#2}, e.g. \hat{x}), then walks the XML to find
  // XMTok[@role='OVERACCENT'] and changes to UNDERACCENT.
  DefConstructor!("\\lx@converttounder Undigested Undigested {}", sub[document, args, _props] {
    // #3 is already digested and absorbed — absorb it into the document
    let thing = args[2].as_ref().unwrap();
    document.absorb(thing, None)?;
    // Find the OVERACCENT token in the last child and change to UNDERACCENT
    let current = document.get_node().clone();
    if let Some(last_child) = current.get_last_child() {
      let acc_nodes = document.findnodes("ltx:XMTok[@role='OVERACCENT']", Some(&last_child));
      if let Some(mut acc) = acc_nodes.into_iter().next() {
        document.set_attribute(&mut acc, "role", "UNDERACCENT")?;
      }
    }
  },
  reversion => sub[_whatsit, args] {
    let mut rev = vec![T_CS!("\\underaccent")];
    rev.push(T_BEGIN!());
    if let Some(arg0) = &args[0] { rev.extend(arg0.revert()?.unlist()); }
    rev.push(T_END!());
    rev.push(T_BEGIN!());
    if let Some(arg1) = &args[1] { rev.extend(arg1.revert()?.unlist()); }
    rev.push(T_END!());
    Ok(Tokens::new(rev))
  });

  DefMath!("\\undertilde{}", "\u{007E}", operator_role => "UNDERACCENT");

  // accents.sty's internals that documents reach. :40-47 `\cc@accent{<mathchar>}{<nucleus>}`, which
  // accents.sty:82-92 make `\hat`, `\bar`, … (`\protect\cc@accent{"705E\relax}`), so a `\hat` written
  // out to a file comes back as `\cc@accent {"705E}{p}` (revtex's bibliography notes in the .bbl,
  // witnesses 2508.19844, 1904.08011, 1109.4509; run 340: 56 first errors): the math accent of that
  // math character (`\mathaccent`, as the `single` option's `\cc@accent`, :26), its code read into
  // `\cc@code` (:41) so a trailing `\relax` in the argument ends it. :60/:111 `\cc@style`, the math
  // style an `\accentset` sets its accent in, which the widely copied
  // `\def\widebar{\accentset{{\cc@style\underline{\mskip10mu}}}}` uses (witnesses 2103.15271,
  // 1309.5701, 2407.19269; run 340: 98 first errors): our `\accentset` sets the accent in its own
  // style, so it changes nothing.
  RawTeX!(
    r"\newcount\cc@code
\def\cc@accent#1#2{\cc@code=#1\relax\mathaccent\cc@code{#2}}
\let\cc@style\relax"
  );
});
