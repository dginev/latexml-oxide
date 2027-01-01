use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: subeqnarray.sty.ltxml L21-22 — both \subeqnarray and
  // \endsubeqnarray carry `locked => 1`. The lock matters because the
  // immediately-following InputDefinitions pulls the raw subeqnarray.sty,
  // which redefines both names; without the lock the raw-TeX version
  // overwrites our subnumbering trampolines. See arXiv:hep-th/0002165.
  // subeqnarray.sty:33-41 is `\eqnarray` with per-row `\slabel` subnumbers,
  // so the environment is our eqnarray (sect07.rs `\eqnarray`) inside the
  // subnumbering group — Perl's binding (subeqnarray.sty.ltxml:21-22) opened
  // plain display math, where every `&` was a stray alignment tab
  // (subeqnarray-sample: Rust 1, Perl 6; pdflatex clean).
  // Guard: `perfect_kernel_batch56::subeqnarray_aligns_with_subnumbers`.
  def_macro_environment("subeqnarray", "",
    "\\lx@equationgroup@subnumbering@begin\\@eqnarray@bindings\\@@eqnarray\
     \\@equationgroup@numbering{numbered=1,preset=1,deferretract=1,grouped=1,aligned=1}\
     \\lx@begin@alignment",
    "\\cr\\lx@end@alignment\\lx@end@eqnarray\\lx@equationgroup@subnumbering@end",
    true)?;

  InputDefinitions!("subeqnarray", noltxml => true, extension => Some(Cow::Borrowed("sty")));
  // subeqnarray.sty:66-75 `\slabel{key}` names the row's subequation by writing `\newlabel{key}{{\thesubequation}…}`
  // to the aux file, which a single LaTeXML pass never reads back, so every `\ref` to it dangled (1612.09273's
  // `\slabel{bl}`, `\slabel{bt}`). The row is our subnumbered equation, so the key is its `\label`; in an amsmath
  // display, whose rows are not stepped yet, the key names the equation above (1909.13687). Locked over the raw file's.
  DefMacro!("\\slabel{}", "\\lx@subequation@label{#1}", locked => true);
});
