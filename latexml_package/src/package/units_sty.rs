use latexml_core::document::get_node_qname;

use crate::prelude::*;

/// Perl: units_assert_units — walks DOM and sets role=ID, class=ltx_unit on UNKNOWN XMToks
fn units_assert_units(document: &mut Document, node: &Node) -> Result<()> {
  let qname = get_node_qname(node);
  let tag = to_string(qname);
  if tag == "ltx:XMTok" {
    let role = node.get_attribute("role").unwrap_or_default();
    if role == "UNKNOWN" || role.is_empty() {
      let mut n = node.clone();
      n.set_attribute("role", "ID")?;
      document.add_class(&mut n, "ltx_unit")?;
    }
  } else if !tag.is_empty() {
    for child in document.findnodes("*", Some(node)) {
      units_assert_units(document, &child)?;
    }
  }
  Ok(())
}

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: units.sty.ltxml
  RequirePackage!("nicefrac");

  // Helper for text mode content in units
  DefConstructor!("\\helper@ams@text {}",
    "<ltx:text _noautoclean='1' _noautoclose='1'>#1</ltx:text>",
    mode => "restricted_horizontal",
    reversion => "#1"
  );

  // units.sty:41-73, its own test for an empty value: Perl's `\ifx.#1.` ate a value's leading point (`\unit[.5]{K}`) and
  // left its `\else` to a `\unit` nested in the value (1103.6221; KNOWN_PERL_ERRORS #1615).
  RawTeX!(r"\def\lx@units@value#1{\begingroup\def\0{#1}\expandafter\endgroup\ifx\0\@empty\else#1\ltx@units@spacing\fi}
\DeclareRobustCommand*{\unit}[2][]{\lx@units@value{#1}\ifmmode\lx@units@assertunits{\mathrm{#2}}\else\lx@units@text{#2}\fi}
\DeclareRobustCommand*{\unitfrac}[3][]{\lx@units@value{#1}\lx@units@assertunits{\ifmmode\nicefrac[\mathrm]{#2}{#3}\else\nicefrac{#2}{#3}\fi}}");

  // In text the unit stands bare (units.sty:51): a formula it leaves open, `\unit[6]{keV$_{ee}}$`, goes on after it
  // (1602.08884), while our constructor's argument would end it.
  DefMacro!("\\lx@units@text{}", sub[(unit)] {
    let mut level = 0i32;
    let mut open = false;
    for token in unit.unlist_ref() {
      match token.get_catcode() {
        Catcode::BEGIN => level += 1,
        Catcode::END => level -= 1,
        _ if level != 0 => {},
        _ if token.defined_as(&T_MATH!()) => open = !open,
        _ if token.defined_as(&T_CS!("\\(")) => open = true,
        _ if token.defined_as(&T_CS!("\\)")) => open = false,
        _ => {},
      }
    }
    if open {
      return Ok(unit);
    }
    Ok(Tokens!(T_CS!("\\lx@units@assertunits"), T_BEGIN!(), unit, T_END!()))
  });
  DefConstructor!("\\lx@units@assertunits {}",
    "#1",
    after_construct => sub[document] {
      let node = document.get_node().clone();
      units_assert_units(document, &node)?;
    },
    reversion => "#1"
  );

  // Default: tight spacing (\,)
  Let!("\\ltx@units@spacing", "\\,");

  // Perl units.sty.ltxml L55-58: `tight` / `loose` package options
  // toggle the spacing between value and unit (\, vs ~). Rust had the
  // default Let above but neither option nor the ExecuteOptions('tight')
  // call, so `\usepackage[loose]{units}` silently fell through to tight
  // spacing. Pure additive; no units test exercises these options.
  DeclareOption!("tight", { Let!("\\ltx@units@spacing", "\\,"); });
  DeclareOption!("loose", { Let!("\\ltx@units@spacing", "~");   });
  Digest!("\\ExecuteOptions{tight}")?;
  ProcessOptions!();
});
