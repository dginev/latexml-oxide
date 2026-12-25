use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl emulateapj.sty.ltxml L25-39: capture `\fig` before loading aastex
  // (which may redefine it) and reinstate the pre-existing definition
  // afterwards. Comment in Perl: "collides in arXiv:astro-ph/0002091".
  // Use lookup_definition_stored so the handle round-trips through
  // install_definition's `Into<Stored>` bound.
  let saved_fig = lookup_definition_stored(&T_CS!("\\fig")).ok().flatten();
  // Perl L28: RequirePackage('aastex', withoptions => 1)
  require_package_with_options("aastex")?;
  // (its page is its own, over the class's)
  declare_page_unknown();
  RequirePackage!("epsf");
  if let Some(def) = saved_fig {
    install_definition(def, Some(Scope::Global));
    AssignValue!("\\fig:locked" => 1i64, Some(Scope::Global));
  }
  emulateapj_definitions()?;
});

/// The emulateapj commands (Perl emulateapj.sty.ltxml:30-62), which the emulateapj class binding defines too
/// (emulateapj_cls.rs): emulateapj.cls defines them and loads no emulateapj.sty.
#[rustfmt::skip]
pub fn emulateapj_definitions() -> Result<()> {
  def_macro_noop("\\LongTables")?;
  Let!("\\BeginEnvironment", "\\begin");
  Let!("\\EndEnvironment",   "\\end");
  def_macro_noop("\\BeforeBegin{}{}")?;
  def_macro_noop("\\BeforeEnd{}{}")?;
  def_macro_noop("\\AfterBegin{}{}")?;
  def_macro_noop("\\AfterEnd{}{}")?;
  DefMacro!("\\ApjSectionMarkInTitle{}",         "{#1.\\ }");
  DefMacro!("\\ApjSectionpenalty",               "0");
  DefMacro!("\\AppendixApjSectionMarkInTitle{}", "{#1.\\ }");
  def_macro_noop("\\NullCom{}")?;
  DefMacro!("\\apjsecfont",        "\\small");
  DefMacro!("\\lastfootnote",      "\\small");
  DefMacro!("\\lastpagefootnote",  "\\small");
  DefMacro!("\\lastpagefootnotes", "\\small");
  def_macro_noop("\\tableheadfrac{}")?;
  def_macro_noop("\\tabletypesize{}")?;
  Let!("\\tablefontsize", "\\tabletypesize");
  def_macro_noop("\\subtitle")?;
  DefMacro!("\\submitted{}",   "\\lx@add@date[role=submitted]{#1}");
  // emulateapj.cls:880/884 `\journalinfo`: the journal line of the first page's head, in small capitals, no label
  // (FIDELITY_CHARTER §4, user ruling 2026-10-30; OXIDIZED_DESIGN_DIVERGENCES #921).
  DefMacro!("\\journalinfo{}", "\\lx@add@pubnote[role=journal,name={}]{#1}");
  DefMacro!("\\keywordsname", "Subject headings");
  DefMacro!("\\ulap{}", "\\hbox{#1}");
  DefMacro!("\\dlap{}", "\\hbox{#1}");
  Let!("\\tabcaption", "\\caption");
  DefMacro!("\\format@title@section{}",    "\\lx@tag[][.\\space]{\\thesection}#1");
  DefMacro!("\\format@title@subsection{}", "\\lx@tag[][.\\space]{\\thesubsection}#1");
  DefMacro!("\\format@title@figure{}",     "\\lx@tag[][.\\lx@emdash\\space]{\\lx@fnum@@{figure}}#1");
  DefMacro!("\\format@title@table{}",      "\\lx@tag{\\lx@fnum@@{table}}#1");
  // emulateapj.cls:1303-1313 `\LT@makecaption` prints a longtable's caption as the table's, "Table 4~~Galaxies"
  // (longtable_sty.rs `\lx@longtable@format`). Guard `perfect_kernel_batch68y::emulateapj_deluxetable_is_open_from_its_head`.
  RawTeX!(r"\def\lx@longtable@classformat{}");
  Ok(())
}
