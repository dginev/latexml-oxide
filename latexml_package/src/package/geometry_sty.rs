//! geometry.sty: TeX's own file computes the page, read raw behind a thin layer (Perl's `geometry.sty.ltxml` makes it a
//! no-op). A drawing or a figure is a share of that page: 2605.29955's Figure 1, a tcolorbox `0.5\linewidth` wide.
//! OXIDIZED_DESIGN_DIVERGENCES #1586, #99, #1329.
use crate::{
  prelude::*,
  shipped_class::{class_code_argument, class_code_load_options, shipped_copy_text},
};

/// Pictures in one column take TeX's page (`\lx@page@picture`): the hooks, for each package that sets a page, installed
/// once (twice, a picture calls itself without end: 2002.03332, 1605.04004), after every package has defined its
/// pictures, before a box reads its `width=…\linewidth`.
pub(crate) fn install_svg_page() -> Result<()> {
  if !is_defined("\\lx@svgpage@hooks") {
    RawTeX!(SVG_PAGE_HOOKS);
  }
  Ok(())
}

/// The page of a class or a style that sets it with geometry: its load, and its own keys.
pub fn set_page(keys: &str) -> Result<()> {
  RequirePackage!("geometry");
  raw_tex(&s!("\\geometry{{{keys}}}"))
}

/// [`set_page`], from the paper's copy of the class: the options of the first of its geometry loads `chosen` picks
/// (sn-jnl.cls has one by layout), or its `\geometry{…}`; without a copy `keys`. Keys that hold a macro of the class's
/// own, or none found: the page is not known.
pub fn set_page_of_copy(keys: Option<&str>, chosen: impl Fn(&str) -> bool) -> Result<()> {
  let page = match shipped_copy_text("cls")? {
    Some(copy) => class_code_load_options(&copy, "geometry")
      .into_iter()
      .find(|options| chosen(options))
      .or_else(|| class_code_argument(&copy, "\\geometry")),
    None => keys.map(str::to_string),
  };
  match page {
    Some(keys) if !keys.contains(['\\', '#']) => {
      set_page(&keys)?;
      state_class_page();
      Ok(())
    },
    _ => {
      RequirePackage!("geometry");
      declare_page_unknown();
      Ok(())
    },
  }
}

/// The page of a style that sets it as the document begins, `\usepackage[letterpaper]{geometry}` and
/// `\AtBeginDocument{\newgeometry{…}}` (the NeurIPS styles', arxiv.sty:10-23): the paper's own copy's keys, else `keys`.
pub fn set_page_at_begin_document(keys: &str) -> Result<()> {
  RequirePackage!("geometry", options => vec!["letterpaper".to_string()]);
  let page = match shipped_copy_text("sty")? {
    Some(copy) => class_code_argument(&copy, "\\newgeometry"),
    None => Some(keys.to_string()),
  };
  match page {
    Some(keys) => raw_tex(&s!("\\AtBeginDocument{{\\newgeometry{{{keys}}}}}")),
    None => {
      declare_page_unknown();
      Ok(())
    },
  }
}

#[rustfmt::skip]
const SVG_PAGE_HOOKS: &str = r#"\let\lx@svgpage@hooks\@empty
\AtBeginDocument{%
  \@ifundefined{tcolorbox}{}{%
    \let\lx@svgpage@orig@tcolorbox\tcolorbox
    \def\tcolorbox{\lx@page@picture\lx@svgpage@orig@tcolorbox}}%
  \@ifundefined{tikzpicture}{}{%
    \let\lx@svgpage@orig@tikzpicture\tikzpicture
    \def\tikzpicture{\lx@page@picture\lx@svgpage@orig@tikzpicture}}%
  \@ifundefined{pgfpicture}{}{%
    \let\lx@svgpage@orig@pgfpicture\pgfpicture
    \let\lx@svgpage@orig@endpgfpicture\endpgfpicture
    % \pgfpicture opens its own group internally, so wrap it in an explicit
    % group of our own to keep the width change from leaking past the picture.
    \def\pgfpicture{\begingroup\lx@page@picture\lx@svgpage@orig@pgfpicture}%
    \def\endpgfpicture{\lx@svgpage@orig@endpgfpicture\endgroup}}%
}"#;

LoadDefinitions!({
  // Perl L22-25
  RequirePackage!("keyval");
  RequirePackage!("ifpdf");
  RequirePackage!("ifvtex");
  RequirePackage!("ifxetex");
  install_svg_page()?;
  // The load, and the package's own begin-document hook (geometry.sty:1008-1112), which reads the page.
  RawTeX!(r"\AtBeginDocument{\lx@page@open}\lx@page@open");
  InputDefinitions!("geometry", noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  RawTeX!(GEOMETRY_COMMANDS);
  // A repeat load's options are keys where TeX sees its first load, after a binding's early one (neurips_sty.rs before
  // the paper's neurips_2022.sty:35); otherwise LaTeX's "Option clash", the first options kept (binding/content.rs
  // `apply_new_options_on_reload`).
  AssignValue!("geometry.sty_keyval_setter" => "\\lx@Gm@opt", Scope::Global);
  AssignValue!("geometry.sty_repeat_clash" => true, Scope::Global);
});

/// Each command runs on TeX's page. Without a TeX tree none is defined: they do nothing, as Perl's, and the page is not
/// known. Copies older than v5 (1410.6885's v3.2) define `\geometry` alone. The page's warnings are of its paper.
#[rustfmt::skip]
const GEOMETRY_COMMANDS: &str = r#"\makeatletter
\ifx\geometry\@undefined
  \def\geometry#1{\lx@page@unknown}\let\newgeometry\geometry \let\loadgeometry\geometry
  \def\restoregeometry{\lx@page@unknown}\def\savegeometry#1{}%
\fi
\lx@page@close
\AtBeginDocument{\lx@page@close}
\def\Gm@warning#1{\PackageInfo{geometry}{#1}}
\def\lx@Gm@wrap#1{\ifx#1\@undefined\else\expandafter\let\csname lx@Gm@\string#1\endcsname#1%
  \long\def#1##1{\lx@page@open\csname lx@Gm@\string#1\endcsname{##1}\lx@page@close}\fi}
\lx@Gm@wrap\geometry \lx@Gm@wrap\newgeometry \lx@Gm@wrap\savegeometry \lx@Gm@wrap\loadgeometry
\ifx\restoregeometry\@undefined\else\let\lx@Gm@restoregeometry\restoregeometry
  \def\restoregeometry{\lx@page@open\lx@Gm@restoregeometry\lx@page@close}\fi
\let\lx@Gm@opt\geometry
\makeatother"#;
