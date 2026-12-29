//! The page of a class file the paper ships: the copy is read after its class's binding (`content::read_stand_in_copy`)
//! and leaves TeX's page in the registers, which stand for it where the binding says so ([`take_page_of_copy`]).

use super::*;

/// The `\if@twocolumn` and the `\paperwidth` the binding left, from [`take_page_of_copy`] until its class has loaded.
const COPY_PENDING: &str = "lx@page@of@copy@pending";
/// The registers are the copy's page ([`settle_page_of_copy`]).
const PAGE_OF_COPY: &str = "lx@page@of@copy";

fn set_global<V: Into<Stored>>(name: &str, value: V) {
  assign_value(name, value, Some(Scope::Global));
}

/// The last word of a class binding on its page: a copy of the class the paper ships sets its own, which is TeX's. The
/// copy starts as TeX starts it, in one column on no paper (latex.ltx:20381 `\newdimen\paperwidth`), and the page the
/// binding declared is withdrawn; without a copy that page stands.
pub fn take_page_of_copy() -> Result<()> {
  if !binding_class_is_papers_copy() || binding_class_is_derived() {
    return Ok(());
  }
  let two = x_equals(&T_CS!("\\if@twocolumn"), &T_CS!("\\iftrue"));
  let paper = lookup_dimension("\\paperwidth").unwrap_or_default();
  set_global(PANEL_PAGE, Stored::None);
  set_global(PANEL_BODY_SIZE, Stored::None);
  set_global(TWOCOLUMN_AT_MAKETITLE, false);
  set_global(PANEL_PAGE_UNVERIFIED, true);
  let before = VecDeque::from([Stored::Bool(two), Stored::Dimension(paper)]);
  set_global(COPY_PENDING, Stored::VecDequeStored(before));
  set_length("\\paperwidth", 0, Some(Scope::Global))?;
  leave_flag_to_copy("\\if@twocolumn");
  Ok(())
}

/// `flag`, which the binding set from the options it knows, is false as the copy begins and what the copy makes of it,
/// or never sets (AASTeX 5.0's has no `longabstract`), after it.
pub fn leave_flag_to_copy(flag: &str) {
  if copy_sets_page() {
    let flag = T_CS!(flag);
    let_i(&flag, &T_CS!("\\iffalse"), Some(Scope::Global));
    leave_to_copy(&flag);
  }
}

/// The copy's code sets the page now: [`take_page_of_copy`] has run and its class has not loaded yet.
pub(super) fn copy_sets_page() -> bool {
  matches!(lookup_value(COPY_PENDING), Some(Stored::VecDequeStored(_)))
}

/// The copy loads a standard class, given `options`: the binding has loaded that class, or another base in its place
/// (`content::binding_base_class_stands_for`), so its code does not run again. What it makes of the page is set here.
pub fn copy_loads_class(class: &str, options: Vec<String>) -> Result<()> {
  // (the classes whose size files `standard_class_page` knows; another leaves the page unknown)
  if !copy_sets_page() || !["article", "report", "book"].contains(&class) {
    return Ok(());
  }
  pass_options(class, "cls", options)?;
  let page = standard_class_page(class);
  let global = Some(Scope::Global);
  set_length("\\paperwidth", page.paper.0, global)?;
  set_length("\\paperheight", page.paper.1, global)?;
  set_length("\\columnsep", STANDARD_CLASS_COLUMNSEP, global)?;
  set_length("\\textwidth", page.text, global)?;
  let body = Float::new_f64(standard_class_body_size(class));
  set_global(PANEL_BODY_SIZE, Stored::Float(body));
  set_twocolumn_flag(page.twocolumn)?;
  // (article.cls:111 `\ExecuteOptions{…,oneside,…}`, book.cls:119 `twoside`)
  let sides = last_declared_option(&standard_class_options(class), &["oneside", "twoside"]);
  let two = sides.map_or(class == "book", |sides| sides == "twoside");
  let flag = if two { "true" } else { "false" };
  raw_tex(&s!(r"\global\@twoside{flag}\global\@mparswitch{flag}"))?;
  read_standard_size_file(class, true)
}

/// The class has loaded: its copy's page is the document's where the copy has a body size, its own `\normalsize`'s or the
/// class's it loads. One without its size file (1507.05063's svjour3.cls without svglov3.clo) has none: page unknown.
pub fn settle_page_of_copy() -> Result<()> {
  let Some(Stored::VecDequeStored(before)) = lookup_value(COPY_PENDING) else {
    return Ok(());
  };
  set_global(COPY_PENDING, Stored::None);
  // (mn2e.cls sets no paper: a page geometry or fullpage computes from the engine's own is not known, 1012.1551)
  let own_paper = lookup_dimension("\\paperwidth").is_some_and(|width| width.value_of() > 0);
  if !own_paper && let Some(Stored::Dimension(paper)) = before.get(1) {
    set_length("\\paperwidth", paper.value_of(), Some(Scope::Global))?;
  }
  if copy_own_definition(&T_CS!("\\normalsize")).is_some() {
    set_global(PANEL_BODY_SIZE, Stored::None);
  } else if !matches!(lookup_value(PANEL_BODY_SIZE), Some(Stored::Float(_))) {
    return set_twocolumn_flag(matches!(before.front(), Some(Stored::Bool(true))));
  }
  set_global(PAGE_OF_COPY, true);
  page_is_the_registers();
  set_global(PANEL_PAGE_PAPER, own_paper);
  Ok(())
}

/// The registers are the class's page from here on, and its columns `\if@twocolumn`'s, as in a class that declares none.
fn page_is_the_registers() {
  set_global(PANEL_PAGE, Stored::None);
  set_global(PANEL_PAGE_UNVERIFIED, false);
  state_page_textwidth();
  set_global(COLUMN_OF_A_COPY, false);
}

/// A binding has declared the page of a class built on article, whose `\if@twocolumn` it sets too: without a copy its
/// columns follow the flag, as article's do, however the document turns them (`\@twocolumntrue` by hand).
pub fn columns_follow_the_flag() {
  if !binding_class_is_papers_copy() {
    page_is_the_registers();
  }
}

/// The document begins: latex.ltx:9497's `\normalsize` is the copy's own where it defines one, however it is written,
/// which the binding's own, 10pt, stands for. It is run for its size alone, in the copy's scope and in the page's
/// columns as they are now (svglov3.clo:42-49 branches on `\if@twocolumn`).
pub(super) fn settle_body_size_of_copy() -> Result<()> {
  let ask = TokenizeInternal!(r"\begingroup\normalsize\xdef\lx@copy@f@size{\f@size}\endgroup");
  if page_is_of_copy()
    && let Some(ask) = in_scope_of_copy_defining(&T_CS!("\\normalsize"), ask)
  {
    digest(ask)?;
    let size = do_expand(T_CS!("\\lx@copy@f@size"))?.to_string();
    declare_class_normal_size(size.trim().parse::<f64>().ok());
  }
  Ok(())
}

pub(super) fn page_is_of_copy() -> bool { lookup_bool(PAGE_OF_COPY) }

fn set_twocolumn_flag(two: bool) -> Result<()> {
  raw_tex(if two {
    r"\global\@twocolumntrue"
  } else {
    r"\global\@twocolumnfalse"
  })
}
