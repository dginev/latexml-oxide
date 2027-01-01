//! `latex_constructs` section 5: C.5 Classes, Packages and Page Styles
//!
//! Split verbatim from the single `LoadDefinitions!` body (2026-09-03); the
//! definitions run in the original order from `super::load_definitions`.

use std::cell::RefCell;

use latexml_core::{
  binding::file_substitution::pass_options_to_request,
  definition::{
    expandable::SpecialCall,
    origin::{DefinitionOrigin, with_origin},
  },
  state::locked_binding_token,
};

use super::*;

/// Set while a `{titlepage}` begun on a two-column page holds (`\@restonecoltrue`), whose end sets two columns again.
const TITLEPAGE_RESTORES_TWO_COLUMNS: &str = "lx@titlepage@restonecol";

/// Set by a class whose own `\titlepage` keeps the page's columns (`declare_titlepage_keeps_columns`).
const TITLEPAGE_KEEPS_COLUMNS: &str = "lx@titlepage@keeps@columns";

/// A class binding declares that its `{titlepage}` keeps the page's columns: amsart's, amsproc's and amsbook's
/// `\titlepage` only clears the page (amsart.cls:866-868, amsproc.cls:803-805, amsbook.cls:645-647), where article's,
/// book's and report's go one column.
pub fn declare_titlepage_keeps_columns() {
  assign_value(TITLEPAGE_KEEPS_COLUMNS, true, Some(Scope::Global));
}

#[path = "replay_boxes.rs"]
mod replay_boxes;
#[path = "title_page_reading.rs"]
pub(crate) mod title_page_reading;

/// latex.ltx `\@parse@version`: `YYYY-MM-DD` / `YYYY/MM/DD` → `YYYYMMDD`, 0 if unparsable.
fn parse_version_date(s: &str) -> i64 {
  let parts: Vec<i64> = s
    .split(['-', '/'])
    .filter_map(|p| p.trim().parse::<i64>().ok())
    .collect();
  match parts.as_slice() {
    [y, m, d, ..] => y * 10000 + m * 100 + d,
    [n] if *n > 10000 => *n,
    _ => 0,
  }
}
fn pkgcls_targetdate() -> i64 { lookup_int("pkgcls@targetdate") }
fn pkgcls_targetlabel() -> String {
  with_value("pkgcls@targetlabel", |v| {
    v.map(|s| s.to_string()).unwrap_or_default()
  })
}
fn pkgcls_candidate() -> String {
  with_value("pkgcls@candidate", |v| {
    v.map(|s| s.to_string()).unwrap_or_default()
  })
}
fn pkgcls_clear_request() {
  assign_value("pkgcls@targetdate", 0i64, Some(Scope::Global));
  assign_value("pkgcls@targetlabel", String::new(), Some(Scope::Global));
  assign_value("pkgcls@candidate", String::new(), Some(Scope::Global));
}
/// latex.ltx:19133-19171 `\pkgcls@parse@date@arg`. A leading `=` is a
/// rollback request: its suffix is either a release label or a date. A bare
/// date is only a minimum-version check and does not select an old file.
fn pkgcls_set_request(request: Option<&str>) {
  pkgcls_clear_request();
  let Some(target) = request.and_then(|s| s.trim().strip_prefix('=')) else {
    return;
  };
  let target = target.trim();
  let date = parse_version_date(target);
  if date > 0 {
    assign_value("pkgcls@targetdate", date, Some(Scope::Global));
  } else if !target.is_empty() {
    assign_value("pkgcls@targetdate", 1i64, Some(Scope::Global));
    assign_value(
      "pkgcls@targetlabel",
      target.to_string(),
      Some(Scope::Global),
    );
  }
}
fn require_package_with_rollback(
  package: &str,
  options: Vec<String>,
  request: Option<&str>,
) -> Result<()> {
  let extension = Some(Cow::Owned(package_extension()?));
  pkgcls_set_request(request);
  let result = require_package(package, RequireOptions {
    options,
    extension,
    ..RequireOptions::default()
  });
  pkgcls_clear_request();
  result
}
/// The extension of the files `\usepackage` and `\RequirePackage` load, read at each load (latex.ltx:18627
/// `\@fileswithoptions\@pkgextension`): polyglossia.sty 2023:1175-1186 sets it to `lde` around the
/// `\RequirePackage{gloss-<language>}` of a language file.
fn package_extension() -> Result<String> {
  let extension = do_expand(T_CS!("\\@pkgextension"))?.to_string();
  Ok(if extension.is_empty() {
    "sty".to_string()
  } else {
    extension
  })
}
/// The name of a `\DeclareOption`, expanded as `\csname ds@#1\endcsname` (latex.ltx:18538) reads it.
fn declared_option_name(option: Tokens) -> Result<String> {
  unread_one(T_CS!("\\endcsname"));
  unread(option);
  Ok(read_cs_name()?.with_str(|name| name.strip_prefix('\\').unwrap_or(name).to_string()))
}
/// latex.ltx:19216-19222 `\pkgcls@use@this@release`: load the chosen release
/// and abort the rest of the current file. `\@@input` reads that very file, so
/// it is an INTERPRETABLE source (Perl Package.pm:2124): the loader must not
/// version-strip `parskip-2001-04-09.sty` back to the parskip binding it is
/// loading (parskip.sty:41 `\DeclareRelease{v1}{2001-04-09}{…}`), which warned
/// `recursion:parskip.sty` twice and loaded neither release
/// (biblatex-sbl-ibid, biblatex-sbl-examples `\usepackage{parskip}[=v1]`).
/// Guard: `sweep125_roots::rollback_release_file_is_read`.
fn pkgcls_use_this_release(file: &str) -> Result<()> {
  assign_value("pkgcls@targetdate", 0i64, Some(Scope::Global));
  AssignMapping!("INTERPRETABLE_SOURCES", file => 1);
  let mut toks = vec![T_CS!("\\@addtofilelist"), T_BEGIN!()];
  toks.extend(ExplodeText!(file));
  toks.push(T_END!());
  toks.push(T_CS!("\\@@input"));
  toks.extend(ExplodeText!(file));
  toks.push(T_CS!("\\relax"));
  toks.push(T_CS!("\\endinput"));
  unread(Tokens::new(toks));
  Ok(())
}

/// Keeps a caller's `code` in `cs` as written, `##` as `##` (latex.ltx:18535-18541 `\toks@{#2}\edef\ds@x{\the\toks@}`:
/// asl.cls's option bibay3, 2111.15429; aa.cls, 1411.2743).
pub(super) fn store_code(cs: Token, code: Tokens, scope: Option<Scope>) -> Result<()> {
  definition::expandable::require_balanced(cs, &code)?;
  let options = ExpandableOptions {
    nopack_parameters: true,
    scope,
    ..ExpandableOptions::default()
  };
  def_macro(cs, None, code, Some(options))
}

#[rustfmt::skip]
pub(crate) fn load() -> Result<()> {
  // ======================================================================
  // C.5 Classes, Packages and Page Styles
  // ======================================================================

  // ======================================================================
  // C.5.2 Packages
  // ======================================================================
  // We'll prefer to load package.pm, but will try package.sty or
  // package.tex (the latter being unlikely to work, but....)
  // See Stomach.pm for details
  // Ignorable packages ??
  // pre-defined packages??

  DefMacro!("\\@clsextension", "cls");
  DefMacro!("\\@pkgextension", "sty");
  Let!("\\@currext", "\\@empty");
  Let!("\\@currname", "\\@empty");
  Let!("\\@classoptionslist", "\\relax");
  Let!("\\@raw@classoptionslist", "\\relax");
  // `\@declaredoptions` is the comma list of the options the loading
  // class/package has `\DeclareOption`ed (latex.ltx L18536 `\xdef
  // \@declaredoptions{\@declaredoptions,#1}`, reset per file at L18890). The
  // native `\DeclareOption`/`\ProcessOptions` keep it in the `@declaredoptions`
  // State list (Package.pm L2405/L2511), so the macro renders that list —
  // one source of truth. Perl binds it EMPTY (pool L784); a raw option
  // processor that iterates it itself — scrbase.sty L323/L365 `\@for
  // \CurrentOption:=\@declaredoptions\do{\let\ds@…\relax}` — then never
  // retired the class's `\ds@<opt>` handlers, so the next KOMA member's
  // `\FamilyProcessOptions` re-ran the class's deprecated-option `\ds@`
  // (`tablecaptionabove` → `\KOMAExecuteOptions{captions=tableheading}` under
  // `\@currname`=typearea: "Member `.typearea.sty' … cannot handle option",
  // witness l2tabu/l2tabuen; pdflatex warns only). Guard
  // `perfect_kernel_batch53::declaredoptions_lists_declared_options`.
  DefMacro!("\\@declaredoptions", sub[_args] {
    let declared: Vec<String> = lookup_vecdeque("@declaredoptions")
      .unwrap_or_default()
      .iter()
      .flat_map(|item| match item {
        Stored::String(s) => vec![with(*s, |s| s.to_string())],
        Stored::Strings(ss) => ss.iter().map(|s| with(*s, |s| s.to_string())).collect(),
        _ => Vec::new(),
      })
      .collect();
    Ok(Tokens::new(Explode!(declared.join(","))))
  });
  def_macro_noop("\\@curroptions")?;
  def_macro_noop("\\@unusedoptionlist")?;

  DefConstructor!("\\usepackage PackageOptions ExpandedSemiverbatim []",
                  "<?latexml package='#2' ?#options(options='#options')?>",
    // (sets nothing, so has no size: in a sub-file's preamble run in a box its arguments' width was the box's)
    sizer => 0,
    properties => sub[args] { Ok(options_pi_spelling(args[0].as_ref())) },
    after_digest => sub[whatsit] {
      let options: Option<&Digested> = whatsit.get_arg(1);
      let packages: Option<&Digested> = whatsit.get_arg(2);
      let request: Option<String> = whatsit.get_arg(3).map(|a| a.to_string());
      // Perl latex_constructs.pool.ltxml L795: `$pkg =~ s/\s+//g;` —
      // strip ALL whitespace (including internal) from each package name
      // so author typos like `\usepackage{graphic x}` resolve to graphicx;
      // and a lone brace group goes, as latex.ltx reads the list
      // (`requested_package_names`; `\usepackage{{makecell}}`).
      let package_list = match packages {
        Some(value) => requested_package_names(&value.to_string()),
        None => Vec::new(),
      };
      // `\@pass@ptions` (latex.ltx:18514): the list is `\protected@xdef`ed
      // (a `\myopts` macro expands, protected macros stand) and its braces
      // survive (`\zap@space` only) — see `\documentclass`.
      let options_list = match options {
        Some(opts) => split_trim_options(&protected_xdef_options(opts.revert()?)?.untex()),
        None => Vec::new(),
      };
      respell_file_argument(whatsit, 2)?;
      for package in package_list {
        // Record that THIS source-level \usepackage actually executed (the
        // dep-scan's executed-set gate, content.rs maybe_require_dependencies,
        // reads `<pkg>.usepackage_executed` to distinguish a top-level require
        // from one inside a false `\if…\fi` the raw-load skipped). Set only
        // here in the constructor — NOT in require_package — so the dep-scan's
        // own programmatic require_package loads don't self-populate the set.
        assign_value(&s!("{package}.usepackage_executed"), true, Some(Scope::Global));
        require_package_with_rollback(&package, options_list.clone(), request.as_deref())?;
      }
      Ok(Vec::new())
    }
  );

  DefConstructor!("\\RequirePackage PackageOptions ExpandedSemiverbatim []",
  "<?latexml package='#2' ?#options(options='#options')?>",
    sizer => 0,
    properties => sub[args] { Ok(options_pi_spelling(args[0].as_ref())) },
  after_digest => sub[whatsit] {
    let options: Option<&Digested> = whatsit.get_arg(1);
    let packages: Option<&Digested> = whatsit.get_arg(2);
    let request: Option<String> = whatsit.get_arg(3).map(|a| a.to_string());
    // Perl latex_constructs.pool.ltxml: `\RequirePackage` mirrors
    // `\usepackage`, with the same `$pkg =~ s/\s+//g;` whitespace strip
    // and latex.ltx's brace-group strip (`requested_package_names`).
    let package_list = match packages {
      Some(value) => requested_package_names(&value.to_string()),
      None => Vec::new(),
    };
    let options_list: Vec<String> = match options {
      Some(opts) => split_trim_options(&protected_xdef_options(opts.revert()?)?.untex()),
      None => Vec::new(),
    };
    respell_file_argument(whatsit, 2)?;
    for package in package_list {
      // See \usepackage above — record the executed source-level require for
      // the dep-scan's executed-set gate.
      assign_value(&s!("{package}.usepackage_executed"), true, Some(Scope::Global));
      require_package_with_rollback(&package, options_list.clone(), request.as_deref())?;
    }
    Ok(Vec::new())
  });

  DefConstructor!("\\LoadClass PackageOptions ExpandedSemiverbatim []",
    "<?latexml class='#2' ?#options(options='#options')?>",
    properties => sub[args] { Ok(options_pi_spelling(args[0].as_ref())) },
    after_digest => sub[whatsit] {
      let options_arg: Option<&Digested> = whatsit.get_arg(1);
      let class_arg: Option<&Digested> = whatsit.get_arg(2);
      // (whitespace and a lone brace group go as latex.ltx reads the name: `requested_class_name`)
      let requested = class_arg.map(|c| c.to_string()).unwrap_or_default();
      let class = requested_class_name(&requested);
      let options: Vec<String> = match options_arg {
        Some(opts) => split_trim_options(&protected_xdef_options(opts.revert()?)?.untex()),
        None => Vec::new(),
      };
      respell_file_argument(whatsit, 2)?;
      load_class(&class, options.clone(), Tokens!())?;
      copy_loads_class(&class, options)?;
      settle_chapter_after_class_load()?;
    }
  );

  // Related internal macros for package definition
  // Internals used in Packages.
  // K12: a pLaTeX/upLaTeX class or package (`\NeedsTeXFormat{pLaTeX2e}`,
  // jsarticle.cls:14) declares the pTeX input processor, under which kanji
  // and kana join control-word names (`state::is_ptex_kanji_letter`) — set
  // before the class writes `\newif\if西暦` (jsarticle.cls:1927). Global, like
  // `LUATEX_PROFILE`; never raised by a `LaTeX2e` document, so pdfTeX
  // documents keep kanji OTHER (both LaTeXML engines' historical behavior and
  // pdflatex's).
  // A pLaTeX/upLaTeX declaration also brings the format's registers (`allocate_ptex_format_registers`).
  DefPrimitive!("\\NeedsTeXFormat{}[]", sub[(format, _date)] {
    let format = format.to_string();
    let format = format.trim();
    if format == "pLaTeX2e" || format == "upLaTeX2e" {
      if !lookup_bool("PTEX_PROFILE") {
        AssignValue!("PTEX_PROFILE" => true, Scope::Global);
      }
      crate::latex_constructs_rust_only::allocate_ptex_format_registers()?;
    }
  });

  // The version is stored expanded: `\protected@xdef` for a package or class
  // (latex.ltx:18481-18483 `\@pr@videpackage`), `\xdef` for a file (:22454-22457
  // `\@providesfile`). Date tests parse it (`\@ifpackagelater` → `\@ifl@t@r`):
  // expl3.sty's `\ProvidesExplPackage{expl3}{\ExplFileDate}…` stored unexpanded
  // read as the year alone, "too old" for ctex, xparse and l3keys2e.
  DefPrimitive!("\\ProvidesClass{}[]", sub[(class, version_opt)] {
    provides_file(class, version_opt, "cls")?;
  });

  // Note that these, like LaTeX, define macros like \var@mypkg.sty to give the version info.
  DefMacro!("\\ProvidesPackage{}[]", sub[(package, version_opt)] {
    provides_file(package, version_opt, "sty")?;
  });

  DefMacro!("\\ProvidesFile{}[]", sub[(file, version_opt)] {
    let ver_cs = T_CS!(s!("\\ver@{file}"));
    let version = do_expand(version_opt.unwrap_or_default())?;
    DefMacro!(ver_cs, None, version, scope => Some(Scope::Global));
  });

  // latex.ltx:19172-19280 — the package/class RELEASE ROLLBACK
  // (`\RequirePackage{doc}[=v2]`, `[2021-06-01]`): `\@onefilewithoptions`
  // records the request (`pkgcls@targetdate` = 1 for a label, YYYYMMDD for a
  // date, 0 = none) and the file's `\DeclareRelease{label}{date}{file}` /
  // `\DeclareCurrentRelease{label}{date}` lines pick the release, load it
  // (`\pkgcls@use@this@release`: `\@@input file\relax\endinput`) and abort
  // the rest of the current file. Both were no-ops here (Perl
  // latex_constructs.pool:851 "anything useful?"), so nlctdoc.cls:122
  // `\RequirePackage{doc}[=v2]` got doc v3 and dox.sty:162
  // `\let\SpecialMacroIndex\SpecialUsageIndex` copied v3's 0-arg alias
  // (doc.sty:1228) into a self-loop — every Talbot manual's `\DescribeMacro`
  // ran away (testidx-manual TokenLimit; Perl hangs identically). Guard:
  // `perfect_kernel_batch54::package_release_rollback_loads_the_named_release`.
  DefPrimitive!("\\DeclareRelease{}{}{}", sub[(label, date, file)] {
    let td = pkgcls_targetdate();
    if td > 0 {
      let label = label.to_string();
      let date = date.to_string().trim().to_string();
      let file = file.to_string().trim().to_string();
      if date.is_empty() {
        if td == 1 && pkgcls_targetlabel() == label {
          pkgcls_use_this_release(&file)?;
        }
      } else if td > 1 {
        if parse_version_date(&date) > td {
          let candidate = pkgcls_candidate();
          if candidate.is_empty() {
            Warn!("unexpected", "rollback",
              s!("Suspicious rollback date: no release before {date}; using the earliest known"));
            pkgcls_use_this_release(&file)?;
          } else {
            pkgcls_use_this_release(&candidate)?;
          }
        } else {
          assign_value("pkgcls@candidate", file, Some(Scope::Global));
        }
      } else if pkgcls_targetlabel() == label {
        pkgcls_use_this_release(&file)?;
      }
    }
  });
  DefPrimitive!("\\DeclareCurrentRelease{}{}", sub[(label, date)] {
    let td = pkgcls_targetdate();
    if td > 0 {
      if td > 1 {
        if parse_version_date(date.to_string().trim()) > td {
          let candidate = pkgcls_candidate();
          if candidate.is_empty() {
            Warn!("unexpected", "rollback",
              s!("Suspicious rollback date: no release before {}", date.to_string().trim()));
          } else {
            pkgcls_use_this_release(&candidate)?;
          }
        }
      } else if pkgcls_targetlabel() != label.to_string() {
        Error!("unexpected", "rollback",
          s!("Requested version '{}' is unknown", pkgcls_targetlabel()));
      }
    }
  });
  // `\IncludeInRelease{date}{cs}{descr}…body…\EndIncludeInRelease`
  // (LaTeX kernel `latexrelease.sty`). The kernel decides at run-time
  // whether `date` matches the current release; if yes, body runs; if
  // no, body is skipped. Packages like koma-script emit pairs of
  // blocks — one dated for the modern release, one with `0000/00/00`
  // as the always-fallback — wrapping `\newcommand*{\FOO}…`
  // definitions. With our prior `None`-body stub the entire body was
  // dropped on the floor, leaving `\FOO` undefined (witnesses:
  // arXiv:2506.12162 / .15311 — `\FamilyProcessOptions` undefined
  // cascade from scrbase.sty L611). Emit the captured body so the
  // first matching block defines its CSes. The second block in a
  // pair would then redefine via `\newcommand` and erroneously fire
  // "already defined" — but our `\newcommand` ignores redefinitions
  // with an `Info:ignore` (etoolbox_sty.rs:31), so the cascade lands
  // correctly with the most-recent definition still in effect.
  DefMacro!("\\IncludeInRelease{}{}{} Until:\\EndIncludeInRelease",
  sub[(_date, _cs, _descr, body)] {
    Ok(body)
  });
  DefMacro!("\\NewModuleRelease{}{}{} Until:\\EndModuleRelease",
  sub[(_date, _cs, _descr, body)] {
    Ok(body)
  });

  // latex.ltx:18532-18538: `\@ifstar` looks for the star, so an option may be named `*`; the name is read expanded
  // (`\xdef\@declaredoptions`, `\csname ds@#1\endcsname`), as xcolor.sty:115's driver loop and babel.sty's
  // `\DeclareOption{\bbl@opt@main}` write it. Perl compares and stores the name unexpanded (Package.pm:2419-2423).
  DefPrimitive!("\\DeclareOption OptionalMatch:*", sub[(star)] {
    if star.is_some() {
      let code = read_required_arg(ExpansionLevel::Off, "{}")?;
      store_code(T_CS!("\\default@ds"), code, None)?;
      return Ok(Vec::new());
    }
    let option = read_required_arg(ExpansionLevel::Off, "{}")?;
    let code = read_required_arg(ExpansionLevel::Off, "{}")?;
    let option_str = declared_option_name(option)?;
    if option_str.is_empty() {
      // latex.ltx:18535-18538 `\@declareoption`: `\DeclareOption{}` defines `\ds@`, not the default handler that an
      // empty name is to a binding's `DeclareOption` (and to Perl's `\DeclareOption`, latex_constructs.pool.ltxml:874).
      push_value("@declaredoptions", "")?;
      store_code(T_CS!("\\ds@"), code, None)?;
    } else {
      store_code(declare_option_cs(&option_str)?, code, None)?;
    }
    Ok(Vec::new())
  });

  // Perl: latex_constructs.pool.ltxml lines 868-878
  //
  // Options are pushed ONE PER ELEMENT via `pass_options` (Perl
  // Package.pm:2435 `PushValue('opt@…', map { ToString($_) } @options)`
  // spreads the list). Pushing the whole `Vec<String>` stored it as a single
  // nested `Stored::Strings`, which the `\opt@<file>` rebuild
  // (content.rs, `Stored::String` singulars) skipped — so every option routed
  // through these primitives read back EMPTY. Witness: brandeis-problemset
  // example.tex (the class forwards `\CurrentOption` to its own .sty, then
  // `\LoadClass[12pt]` clobbered `\@classoptionslist` until batch 56kv, leaving
  // `\opt@` as the only channel; 87-error math-in-title storm).
  //
  // Split brace-aware on the REVERSION (`untex`, braces kept), as
  // `\documentclass`/`\usepackage` do above: the kernel's `\@pass@ptions`
  // (latex.ltx L18509-18526) stores the argument tokens, so
  // `\PassOptionsToPackage{paper={a4},x}{p}` is two options, not three, and
  // `\ProcessKeyOptions` reads them back with their braces intact.
  //
  // The raw record `\@raw@opt@<file>` keeps the argument tokens themselves
  // (`pass_options_with_raw`, latex.ltx:18521-18525); a substituted name's options are its substitute's.
  DefPrimitive!("\\PassOptionsToPackage{}{}", sub[(options, name)] {
    let name_str = Expand!(name).to_string().replace(' ', "");
    let raw = raw_option_argument(options.clone())?;
    let opts = split_trim_options(&protected_xdef_options(options)?.untex());
    pass_options_to_request(&name_str, &package_extension()?, opts, raw)?;
  });

  DefPrimitive!("\\PassOptionsToClass{}{}", sub[(options, name)] {
    let name_str = Expand!(name).to_string().replace(' ', "");
    let raw = raw_option_argument(options.clone())?;
    let opts = split_trim_options(&protected_xdef_options(options)?.untex());
    pass_options_to_request(&name_str, "cls", opts, raw)?;
  });

  // Perl `latex_constructs.pool.ltxml`:
  //   DefConstructor('\RequirePackageWithOptions Semiverbatim []',
  //     "<?latexml package='#1'?>",
  //     beforeDigest => onlyPreamble,
  //     afterDigest => sub {
  //       my $package = ToString($whatsit->getArg(1));
  //       $package =~ s/\s+//g;
  //       RequirePackage($package, withoptions => 1);
  //       return; });
  //
  // Rust used to NO-OP the `\RequirePackage` step (afterDigest was a
  // commented-out reference). That left `\citep`/`\citet` undefined
  // when a paper used a wrapper package that did
  // `\RequirePackageWithOptions{natbib}` (e.g. usbib.sty in
  // arXiv:2512.13468). Port the call to `require_package_with_options`,
  // which already handles the option-list lookup from
  // `opt@<currname>.<currext>`.
  DefConstructor!("\\RequirePackageWithOptions Semiverbatim []",
  "<?latexml package='#1'?>",
  sizer => 0,
  after_digest => sub[whatsit] {
    let pkg_arg: Option<&Digested> = whatsit.get_arg(1);
    let pkg = pkg_arg.map(|c| c.to_string().replace(' ', "")).unwrap_or_default();
    require_package(&pkg, RequireOptions {
      options: calling_file_options()?,
      extension: Some(Cow::Owned(package_extension()?)),
      ..RequireOptions::default()
    })?;
  }
  );

  // Perl `latex_constructs.pool.ltxml`:
  //   DefConstructor('\LoadClassWithOptions Semiverbatim []',
  //     "<?latexml class='#1'?>",
  //     beforeDigest => onlyPreamble,
  //     afterDigest  => sub {
  //       my $class = ToString($whatsit->getArg(1));
  //       $class =~ s/\s+//g;
  //       LoadClass($class, withoptions => 1);
  //       $stomach->leaveHorizontal_internal;
  //       return; });
  //
  // Rust used to NO-OP the `\LoadClass` step — just emitted the PI.
  // That left `\abovecaptionskip`, `\belowcaptionskip`,
  // `\thesubsection`, `\Large`/`\small`/`\footnotesize`, etc. all
  // undefined when a paper used a custom class that did
  // `\LoadClassWithOptions{article}` (e.g. applemlr.cls in
  // arXiv:2512.10685). Port the `LoadClass` call.
  //
  // Perl's `withoptions => 1` = latex.ltx:18637 `\@loadwithoptions`: the
  // calling class's option list becomes the loaded class's
  // (`load_class_with_options`). An empty list here dropped `[amsmath]` on
  // oblivoir.cls → oblivoir-utf.cls (istgame-doc: `\text`/`\binom` undefined).
  // Guard: `perfect_kernel_batch56::load_class_with_options_forwards_the_calling_options`.
  DefConstructor!("\\LoadClassWithOptions Semiverbatim []", "<?latexml class='#1'?>",
    after_digest => sub[whatsit] {
      let class_arg: Option<&Digested> = whatsit.get_arg(1);
      let requested = class_arg.map(|c| c.to_string()).unwrap_or_default();
      let class = requested_class_name(&requested);
      respell_file_argument(whatsit, 1)?;
      load_class_with_options(&class, Tokens!())?;
      copy_loads_class(&class, calling_file_options()?)?;
      settle_chapter_after_class_load()?;
    }
  );
  // Perl: latex_constructs.pool.ltxml L900-903
  DefPrimitive!("\\@onefilewithoptions {} [][] {}", sub[(name, option1, option2, ext)] {
    let name_str = Expand!(name).to_string();
    let ext_str = Expand!(ext).to_string();
    let request = option2.as_ref().map(|o| o.to_string());
    pkgcls_set_request(request.as_deref());
    let opts_str = match option1 {
      Some(o) => protected_xdef_options(o)?.to_string(),
      None => String::new(),
    };
    let options: Vec<String> = opts_str.split(',')
      .map(|s| s.trim().to_string())
      .filter(|s| !s.is_empty())
      .collect();
    let _ = input_definitions(&name_str, NewDefault!(InputDefinitionOptions,
      extension => Some(Cow::Owned(ext_str)),
      handleoptions => true,
      options => options
    ));
    pkgcls_clear_request();
  });

  def_macro_noop("\\CurrentOption")?;

  // Perl: latex_constructs.pool.ltxml lines 907-919
  DefPrimitive!("\\OptionNotUsed", {
    let option = Expand!(T_CS!("\\CurrentOption")).to_string();
    if !option.is_empty() {
      let ext = Expand!(T_CS!("\\@currext")).to_string();
      if ext == "cls" {
        push_value("@unusedoptionlist", option)?;
      }
    }
  });
  DefPrimitive!("\\@unknownoptionerror", {
    let option = Expand!(T_CS!("\\CurrentOption")).to_string();
    let name = Expand!(T_CS!("\\@currname")).to_string();
    Info!(
      "unexpected",
      &option,
      &s!("Unknown option '{}' for {}", option, name)
    );
  });

  DefPrimitive!("\\ExecuteOptions{}", sub[(options)] {
    let expanded = zapped_options(do_expand(options)?.to_string())?.to_string();
    let opts: Vec<&str> = expanded.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    execute_options(&opts)?;
    Ok(Vec::new())
  });

  DefPrimitive!("\\ProcessOptions OptionalMatch:*", sub[(star)] {
    // Perl: ProcessOptions(($star ? (inorder => 1) : ()));
    let inorder = star.is_some();
    process_options(inorder, &[])?;
    Ok(Vec::new())
  });
  DefMacro!("\\@options", "\\ProcessOptions*");

  Let!("\\@enddocumenthook", "\\@empty");
  DefMacro!("\\AtEndOfPackage{}", sub [(code)] {
    let name = Expand!(T_CS!("\\@currname")).to_string();
    let ttype = Expand!(T_CS!("\\@currext")).to_string();
    let hookcs = T_CS!(s!("\\{name}.{ttype}-h@@k"));
    // (what a stand-in's copy registers runs under its provides-mode: `state::copy_provides_wrap`)
    let code = copy_provides_wrap(code);
    // latex.ltx:18896 names the hook with `\csname`, so it is never an undefined cs. TeX's `\g@addto@macro` on that
    // `\relax` defines a self-referencing hook (`\expandafter` leaves `\relax` alone); ours starts it empty.
    if lookup_definition(&hookcs)?.is_none() {
      def_macro(hookcs, None, ExpansionBody::Tokens(Tokens::default()), Some(ExpandableOptions {
        scope: Some(add_to_macro_scope()),
        ..ExpandableOptions::default()
      }))?;
    }
    AddToMacro!(hookcs, code);
  });

  DefMacro!("\\@ifpackageloaded", r"\@ifl@aded\@pkgextension");
  DefMacro!("\\@ifclassloaded", r"\@ifl@aded\@clsextension");
  // \ltx@ifpackageloaded / \ltx@ifclassloaded — LaTeXML-internal aliases
  // for the file-loaded predicates; live in `latex_constructs_rust_only.rs`.
  // Latex.ltx L15252-15256: LaTeX3-style aliases for the file-load
  // tracking commands. The `\If*LoadedTF/AtLeastTF` family is a
  // modern-LaTeX addition not in Perl LaTeXML; it lives in
  // `latex_constructs_rust_only.rs` (which loads last after this file)
  // — so we don't redefine the aliases here.
  DefMacro!("\\@ifl@aded{}{}", sub[(ext, name)] {
  // latex.ltx `\@ifl@aded`: `\ver@<name>.<ext>` (`state::file_loaded`); Perl reads the loader's records
  // (latex_constructs.pool.ltxml:946-953, KNOWN_PERL_ERRORS #1236), OXIDIZED_DESIGN_DIVERGENCES #1015.
  if file_loaded(&s!("{}.{}", Expand!(name), Expand!(ext))) {
    T_CS!("\\@firstoftwo")
  } else {
    T_CS!("\\@secondoftwo")
  }});

  DefMacro!("\\@ifpackagewith", r"\@if@ptions\@pkgextension");
  DefMacro!("\\@ifclasswith", r"\@if@ptions\@clsextension");
  // Perl: latex_constructs.pool.ltxml lines 952-958
  DefMacro!("\\@if@ptions{}{}{}", sub[(ext, name, option)] {
    // latex.ltx `\@if@ptions` `\edef`s the query; expand it exactly as the
    // stored list was (protected macros and `\protect` stand), so the two
    // spellings match.
    let option_str = protected_xdef_options(option)?.to_string();
    let key = s!("opt@{}.{}", Expand!(name), Expand!(ext));
    let found = with_value(&key, |val_opt| {
      if let Some(Stored::VecDequeStored(values)) = val_opt {
        values.iter().any(|v| v.to_string() == option_str)
      } else {
        false
      }
    });
    if found {
      T_CS!("\\@firstoftwo")
    } else {
      T_CS!("\\@secondoftwo")
    }
  });
  DefMacro!(
    "\\@ptionlist {}",
    r"\@ifundefined{opt@#1}\@empty{\csname opt@#1\endcsname}"
  );

  // latex.ltx:1832 `\long\def\g@addto@macro#1#2{\begingroup\toks@\expandafter
  // {#1#2}\xdef#1{\the\toks@}\endgroup}`: append `#2` to the token-body macro
  // `#1` at DIGESTION (the `\xdef`), not at expansion. This is a State side
  // effect, so — like `\newif` — the faithful binding is a non-expandable
  // `DefPrimitive` routed through `AddToMacro!` (Perl `AddToMacro`,
  // Package.pm:2534-2549). Two behaviors this preserves that a raw
  // `\def`/expandable macro does not:
  //  * Perl's expandability GUARD (Package.pm:2534). Appending to a
  //    non-expandable target — e.g. the `\normalsize` font-switch primitive
  //    (`DefPrimitive!("\\normalsize", …)`, article_cls.rs:133) — must warn and
  //    ignore, not `\xdef` the primitive token verbatim into
  //    `\gdef\normalsize{\normalsize …}`, a self-reference that trips
  //    `recursion:\normalsize`. The `\g@addto@macro\normalsize{…}` display-skip
  //    idiom is common; witnesses 2605.04771 / 2605.05185 / 2605.14952 /
  //    2605.18633 (article papers) go from one Rust error to Perl's exact
  //    output: 0 errors + one `Warning:unexpected:\normalsize … is not an
  //    expandable control sequence`.
  //  * The batch-54 numspell fix (KPE #170): a `\g@addto@macro` right after an
  //    `\ifnum` operand — `\ifnum\numspell@group@digit@i>0 \numspell@{ hundred}
  //    \fi` with `\numspell@#1` = `\g@addto@macro\thenumspell{#1}`
  //    (numspell-english.sty:79-105) — must NOT fire in a false branch (Perl
  //    :968 made it an expandable macro-with-side-effect, so the number scan's
  //    one-token look-ahead, tex.web §444, EXECUTED it; numspell 12 errors).
  //    A non-expandable primitive halts that look-ahead exactly as the former
  //    raw `\def`'s leading `\begingroup` did. Trigger: `\def\out{}\ifnum0>0
  //    \g@addto@macro\out{WRONG}\fi[\out]`. Guard:
  //    `perfect_kernel_batch54::g_addto_macro_appends_at_digestion`.
  DefPrimitive!("\\g@addto@macro DefToken {}", sub[(cs, tokens)] {
    // (a stand-in's copy's append to the document hooks registers nothing: `state::copy_provides_defers_hook_write`;
    // qm2008_abs.cls's ltxgrid page grid, 0805.2253)
    if !copy_provides_defers_hook_write(&cs) {
      // Our `\document` (a macro over the constructor) refuses the addition, as Perl's unexpandable one does. An
      // appended `\maketitle` (by meaning, a `\let` copy too) is noted for the title-page check, `\lx@note@title@page`:
      // the class prints its title page at the end of `\begin{document}`, cup-journal.cls:1014; 2207.13252, 2603.00371.
      if x_equals(&cs, &T_CS!("\\lx@orig@document")) {
        if cs == T_CS!("\\document") && tokens.unlist_ref().iter().any(|t| t.defined_as(&T_CS!("\\maketitle"))) {
          AssignValue!("lx_title_page_at_begin_document" => true, Some(Scope::Global));
        }
        Warn!("unexpected", cs, s!("{cs} stands for the document constructor"), "Ignoring addition");
      } else {
        AddToMacro!(cs, tokens);
      }
    }
  });
  DefMacro!("\\addto@hook DefToken {}", "#1\\expandafter{\\the#1#2}");

  // latex.ltx:18405-18411: compare the file's `\ver@<file>` date, which the
  // loader defines for every package and class it loads (the file's own
  // `\ProvidesPackage` date, else `\fmtversion`; content.rs). Perl assumes
  // "later" (latex_constructs.pool.ltxml:972), so a package not loaded yet
  // answered true as well: yathesis.cls:459 `\@ifpackagelater{babel}{2013/04/15}
  // {\PassOptionsToPackage{main=…}{babel}}` ran before babel was loaded, the
  // class passed `main=` again at :519, and babel refused the second (TeX Live
  // class census 2026-09-24; KPE #238).
  DefMacro!("\\@ifpackagelater", "\\@ifl@ter\\@pkgextension");
  DefMacro!("\\@ifclasslater", "\\@ifl@ter\\@clsextension");
  DefMacro!("\\@ifl@ter{}{}", "\\expandafter\\@ifl@t@r\\csname ver@#2.#1\\endcsname");
  Let!("\\AtEndOfClass", "\\AtEndOfPackage");

  def_macro_noop("\\AtBeginDvi {}")?;

  TeX!(
    r###"
  \def\@ifl@t@r#1#2{%
    \ifnum\expandafter\@parse@version@#1//00\@nil<%
          \expandafter\@parse@version@#2//00\@nil
      \expandafter\@secondoftwo
    \else
      \expandafter\@firstoftwo
    \fi}
  \def\@parse@version@#1{\@parse@version0#1}
  \def\@parse@version#1/#2/#3#4#5\@nil{%
  \@parse@version@dash#1-#2-#3#4\@nil
  }
  \def\@parse@version@dash#1-#2-#3#4#5\@nil{%
    \if\relax#2\relax\else#1\fi#2#3#4 }"###
  );

  //======================================================================
  // Somewhat related I/O stuff
  // latex.ltx:228-281, the UNIX/DOS-style parser (`\@currdir` = `./`), taken
  // verbatim. Perl (pool:980) instead fully expands the argument, runs
  // `pathname_split` and re-tokenizes the pieces with `ExplodeText` — which
  // re-LETTERS them, so a caller that `\@onelevel@sanitize`s its argument
  // first (currfile.sty:78-85, then `\ifx\@tempa\currfilename` against
  // another sanitized string; import.sty; docstrip) sees a catcode mismatch
  // that real LaTeX never has. The raw macro keeps the argument's own tokens
  // in `\filename@area/base/ext`, exactly like latex.ltx. Perfect-kernel P50;
  // guard `perfect_kernel_batch50::filename_parse_keeps_argument_catcodes`.
  TeX!(
    r###"
  \def\filename@parse#1{%
    \let\filename@area\@empty
    \expandafter\filename@path#1/\\}
  \def\filename@path#1/#2\\{%
    \ifx\\#2\\%
       \def\reserved@a{\filename@simple#1.\\}%
    \else
       \edef\filename@area{\filename@area#1/}%
       \def\reserved@a{\filename@path#2\\}%
    \fi
    \reserved@a}
  \def\filename@simple#1.#2\\{%
    \ifx\\#2\\%
      \let\filename@ext\relax
      \edef\filename@base{#1}%
    \else
      \filename@dots{#1}#2\\%
    \fi}
  \def\filename@dots#1#2.#3\\{%
    \ifx\\#3\\%
      \def\filename@ext{#2}%
      \edef\filename@base{#1}%
    \else
      \filename@dots{#1.#2}#3\\%
    \fi}
  \def\filename@dot#1.\\{#1}"###
  );

  // latex.ltx initializes \@filelist to \@gobble, which eats the leading comma
  // from the first \@addtofilelist call. We replicate this by using \@gobble.
  DefMacro!("\\@filelist", "\\@gobble");
  DefMacro!("\\@addtofilelist{}", sub[(arg)] {
    let expansion = Expand!(Tokens!(T_CS!("\\@filelist"), T_OTHER!(","), arg.unlist()));
    DefMacro!("\\@filelist",None,expansion);
    Vec::new()
  });

  // Float-list bookkeeping stubs — Perl: latex_constructs.pool.ltxml L1015-1028.
  // \@toplist/\@botlist/etc. are ignored (LaTeXML doesn't track float-page
  // placement), but they need to be defined so latex.ltx-driven code paths
  // that consult them (e.g. via `\@cons`) don't error on `\@empty` lookups.
  // latex.ltx:20466 `\long\def \@topnewpage [#1]{…}`: the bracketed spanning header `\twocolumn[…]` hands it, typeset
  // here in place. Perl's `\@topnewpage{}` (L1020) read the `[` as its argument, so a class's own `\twocolumn` that
  // ends `\@ifnextchar[{\@topnewpage}{}` (jpsj.sty:170-173, replayed with its `\maketitle`: cond-mat0011490,
  // cond-mat0101276, quant-ph9911038) printed "[" and "]" around it (KNOWN_PERL_ERRORS #982). latex.ltx sets the header
  // in a `\vbox` of its own: here a paragraph of its own in a group, as `\twocolumn[…]` below sets it, so its
  // `\Large\centering` stays in it.
  // Its width is the text's (:20473-20474 `\hsize\textwidth \@parboxrestore`), in two columns wider than the column.
  TeX!(r"\long\def\@topnewpage[#1]{\par{\hsize\textwidth\linewidth\hsize\noindent#1\par}}");
  DefMacro!(
    "\\@next{}{}{}{}",
    r"\ifx#2\@empty #4\else\expandafter\@xnext #2\@@#1#2#3\fi"
  );
  TeX!(r"\def\@xnext \@elt #1#2\@@#3#4{\def#3{#1}\gdef#4{#2}}");
  Let!("\\@elt", "\\relax");
  // `\@freelist` stays the format's (latex.ltx:20334-20352): `\newinsert` takes its box from it once the registers are past
  // `\insc@unt` (:452-475). Perl empties it (L1024), so each insert was the last allocated register (KNOWN_PERL_ERRORS
  // #1529; 1507.03634).
  // `\@currbox` is NOT a list: real LaTeX `\let`s it to an unexpandable box
  // register (`\@next\@currbox\@freelist` in `\@xfloat`, latex.ltx:17443; the
  // freelist boxes come from `\newbox`, :424/442) and code uses it as one —
  // `\setbox\@currbox`, `\ht\@currbox`, `\string\@currbox`. Perl's empty
  // macro (latex_constructs.pool.ltxml:1025) makes dpfloat.sty:83-85
  // `\@namedef{LP:\expandafter\string\@currbox}` expand `\@currbox` to
  // NOTHING, so `\string` eats the `\endcsname` and the `\csname` scan runs
  // to the end of the document (memman 995/1001 errors, KNOWN_PERL_ERRORS
  // #115). A box register is what the kernel has. Guard:
  // `perfect_kernel_batch52::currbox_is_a_box_register`.
  // `\newinsert` leaves `\@currbox` at the box it took; a float has this one again (`before_xfloat`).
  TeX!(r"\newbox\@currbox \let\lx@currbox\@currbox");
  def_macro_noop("\\@toplist")?;
  def_macro_noop("\\@botlist")?;
  def_macro_noop("\\@midlist")?;
  def_macro_noop("\\@currlist")?;
  def_macro_noop("\\@deferlist")?;
  def_macro_noop("\\@dbltoplist")?;
  def_macro_noop("\\@dbldeferlist")?;
  def_macro_noop("\\@startcolumn")?;

  // Perl: latex_constructs.pool.ltxml L5510 — `Let('\@begindocumenthook', '\@empty');`
  // \@begindocumenthook is fired by `\document` (latex.ltx); we install it as
  // an alias of \@empty so that path is a no-op in the no-expl3-hooks case.
  // (When expl3-code.tex *is* loaded, our `\document` constructor dispatches
  // through `\hook_use:n{begindocument}` instead — see line 2820+ comment.)
  Let!("\\@begindocumenthook", "\\@empty");

  // latex.ltx's `\@onlypreamble` list (the dump's, :1224-1226), walked by `\begin{document}` (mod.rs
  // `disable_preamble_commands`). Perl L5511 empties it; without a dump it is Perl's own `onlyPreamble` set.
  if lookup_definition(&T_CS!("\\@preamblecmds"))?.is_none() {
    DefMacro!(
      "\\@preamblecmds",
      r"\do\documentclass\do\documentstyle\do\usepackage\do\RequirePackage\do\RequirePackageWithOptions\do\LoadClass\do\LoadClassWithOptions\do\@onlypreamble"
    );
  }
  // latex.ltx:9019 `\def\@notprerr{\@latex@error{Can be used only in
  // preamble}\@eha}`. `\document` (latex.ltx:9521-9522) runs
  // `\gdef\do#1{\global\let#1\@notprerr}\@preamblecmds`, and because
  // `\@preamblecmds` is itself `\@onlypreamble` (latex.ltx:1228) it ends up
  // `\let` to `\@notprerr` — the probe lppl.tex:44 uses
  // (`\ifx\@preamblecmds\@notprerr`) to tell "inside a running document"
  // from "standalone"; the standalone branch `\let\endLPPLicense\enddocument`
  // ends the whole document at the license (beameruserguide lost 16 of 26
  // chapters). Perl defines neither (SHARED); OXIDIZED_DESIGN_DIVERGENCES #226.
  DefMacro!("\\@notprerr", "\\@latex@error{Can be used only in preamble}\\@eha");
  // The `\@notprerr` of a loader `\begin{document}` wrapped (mod.rs `disable_preamble_commands`): none inside a
  // package or class load (`\@currext`), which pdflatex never performs after the preamble, nor while a binding runs a
  // sub-file's preamble (Perl's `inPreamble`, standalone_sty.rs).
  DefMacro!("\\lx@notprerr", sub[_args] {
    if lookup_bool_sym(pin!("inPreamble")) {
      return Ok(Tokens!());
    }
    let ext = if lookup_definition(&T_CS!("\\@currext"))?.is_some() {
      do_expand(T_CS!("\\@currext"))?.to_string()
    } else {
      String::new()
    };
    Ok(if matches!(ext.trim(), "sty" | "cls") { Tokens!() } else { Tokens!(T_CS!("\\@notprerr")) })
  });

  // Perl L5536-5539: q-tokens used by \@notdefinable error formatting and by
  // various pattern-quoting expansion paths (e.g. \GenericWarning padding).
  DefMacro!("\\@qend", None, "end");
  DefMacro!("\\@qrelax", None, "relax");
  DefMacro!("\\@spaces", None, "\\space\\space\\space\\space");
  // Perl: `Let('\@sptoken', T_SPACE)` — alias for the literal SPACE token
  // (catcode 10), NOT the `\space` macro. Used by makecell.sty's `\ifx
  // \@sptoken\TeXr@temp` next-token check, which requires Token-level
  // (not macro-level) equivalence to a real space.
  Let!("\\@sptoken", T_SPACE!());

  //======================================================================
  // C.5.3 Page Styles
  //======================================================================
  // Ignored
  // Perl 74181415 (#2442): page counter starts at 1, not 0.
  NewCounter!("page");
  SetCounter!("page" => Number::new(1));
  DefMacro!("\\@mkboth", "\\@gobbletwo");
  DefMacro!(
    "\\ps@empty",
    "\\let\\@mkboth\\@gobbletwo\\let\\@oddhead\\@empty\\let\\@oddfoot\\@empty\
     \\let\\@evenhead\\@empty\\let\\@evenfoot\\@empty"
  );
  DefMacro!(
    "\\ps@plain",
    "\\let\\@mkboth\\@gobbletwo\
     \\let\\@oddhead\\@empty\\def\\@oddfoot{\\reset@font\\hfil\\thepage\
     \\hfil}\\let\\@evenhead\\@empty\\let\\@evenfoot\\@oddfoot"
  );
  Let!("\\@leftmark", "\\@firstoftwo");
  Let!("\\@rightmark", "\\@secondoftwo");

  // Expandable no-op MACROS, not primitives (Perl latex_constructs.pool.ltxml
  // L997-998 uses DefPrimitive). latex.ltx L18297-18300 defines `\pagestyle`
  // as a plain `\def`, and scrlayer.sty L2183-2196 patches it with the
  // triple-`\expandafter` freeze (`\renewcommand*\pagestyle[1]{\expandafter
  // \reserved@a\pagestyle{#1}…}`) that inlines the OLD body at definition
  // time. A non-expandable primitive cannot be inlined, so the literal
  // `\pagestyle{#1}` survives in the new body and `\AtBeginDocument
  // {\pagestyle{test}}` (scrlayer.sty L2198-2213) recurses forever
  // (Fatal:Timeout:PushbackLimit / Recursion; Perl 0.8.8 hangs on the same
  // 13-line freeze repro). The page style stays ignored either way — only
  // gullet-expandability is restored. Witness DEMO-TUDaPhD/TUDaThesis,
  // neoschool, bfh-ci (raw scrlayer-scrpage). KNOWN_PERL_ERRORS #121; guard
  // `perfect_kernel_batch53::pagestyle_expandafter_freeze_terminates`.
  // latex.ltx:18297-18300 `\pagestyle{#1}` runs `\ps@#1`. A page style's body only
  // `\def`s/`\let`s the head/foot macros (inert here), but classes define macros
  // there: dccpaper-base.sty:387-470 sets `\TitleHead`/`\NormalHead` inside
  // `\ps@title`/`\ps@dccpaper` (idcc, ijdc-v14, ijdc-v9; class census 2026-09-24).
  // An undefined style stays silent (no `\undefinedpagestyle`), and it stays an
  // expandable macro for the freeze above. `\thispagestyle` (latex.ltx:18301-18304,
  // deferred to the page builder) stays a no-op. Beyond Perl (:997, a no-op).
  DefMacro!("\\pagestyle{}", "\\@ifundefined{ps@#1}{}{\\@nameuse{ps@#1}}");
  def_macro_noop("\\thispagestyle{}")?;
  def_mark("\\markright{}")?;
  def_mark("\\markboth{}{}")?;
  def_primitive_noop("\\leftmark")?;
  def_primitive_noop("\\rightmark")?;
  // latex.ltx:14893-14895: the page counter restarts at 1 and `\thepage` prints it in the style
  // (Perl: a no-op, latex_constructs.pool.ltxml:1003; KNOWN_PERL_ERRORS #399) — a macro, so
  // reledmac's `\pretocmd{\pagenumbering}` (reledmac.sty:6607-6611) patches it.
  DefMacro!(
    "\\pagenumbering{}",
    "\\global\\c@page\\@ne\\gdef\\thepage{\\csname @#1\\endcsname\\c@page}"
  );
  // Perl: DefMacro('\twocolumn[]', '\ifx.#1.\else\par\noindent#1\fi\par').
  //
  // SURPASS-PERL (OXIDIZED_DESIGN): the optional argument is a one-column-
  // spanning header; real LaTeX typesets it in a box (`\@topnewpage`), so any
  // font/alignment declaration inside it (`\centering`, `\Large`, …) is scoped
  // to the header and does NOT leak into the body. Perl's simplified macro
  // splices `#1` unscoped, so a `\Large` in the header runs on into everything
  // after — e.g. cvpr's `\maketitlesupplementary` does
  // `\twocolumn[\centering\Large … Supplementary Material …]`, and the whole
  // Supplementary section renders oversized. (Perl escapes this only because it
  // has no cvpr binding and never runs `\maketitlesupplementary` at all.) Wrap
  // `#1` in a group with its own `\par`, matching the box scope real LaTeX
  // gives it. Witness html_feedback#6638 (arXiv:2511.14625v1).
  // The header is tested for emptiness here, not by an `\ifx.#1.` around it (Perl
  // latex_constructs.pool.ltxml:1015): LaTeX typesets it (`\@topnewpage`) inside no conditional of its own, so a
  // header spanning the document's conditional — achemso's `\ifpreprint\else\twocolumn[…\fi …\ifpreprint\else]\fi`,
  // price.sty's `\ifmulticol\twocolumn[\begin{@twocolumnfalse}\fi …` — had its `\fi` end the test instead
  // (1810.09262, 1812.09662, 1904.00825, 1912.04806; KNOWN_PERL_ERRORS #672). Guard:
  // `perfect_kernel_batch66r::twocolumn_header_spans_a_conditional`.
  //
  // `\twocolumn` sets `\global\@twocolumntrue` and `\onecolumn` `\global\@twocolumnfalse`, as latex.ltx:20430-20465
  // does (Perl sets neither): classes branch on the flag after their own `\twocolumn`. The ACM 1.8 family
  // (acm_proc_article-sp.cls:1441, vldb.cls, sig-alternate.cls) ends with `\twocolumn`, and its `\keywords` is
  // `\if@twocolumn\section*{Keywords}\else\small\quotation\fi` (vldb.cls:778-782): with the flag false the quotation's
  // list was never closed and held the rest of the document (1212.6177, 1710.00867, 1609.00969, 1407.2279: "<ltx:section>
  // isn't allowed in <ltx:item>"). The line registers follow (`set_column_registers`, latex.ltx:20456-20460;
  // `\col@number` is left alone). KNOWN_PERL_ERRORS #901; guard
  // `perfect_kernel_batch69b::twocolumn_sets_the_twocolumn_flag`. A class's declared page (`declare_panel_page`, the
  // panel grid rule) is in two columns from here on, or in one after `\onecolumn` (latex.ltx:20430-20465
  // `\columnwidth\textwidth`): a `[twocolumn]` article's `\onecolumn` appendix sets its floats against the 469pt text.
  DefMacro!("\\twocolumn[]", sub[args] {
    let header: Option<Tokens> = args.into_iter().next().unwrap().into();
    let mut tokens =
      vec![T_CS!("\\global"), T_CS!("\\@twocolumntrue"), T_CS!("\\lx@panel@page@twocolumn"), T_CS!("\\par")];
    if let Some(header) = header.filter(|header| !header.is_empty()) {
      // (set at the text width, as `\@topnewpage` sets it: latex.ltx:20473-20474)
      tokens.extend([
        T_BEGIN!(),
        T_CS!("\\hsize"),
        T_CS!("\\textwidth"),
        T_CS!("\\linewidth"),
        T_CS!("\\hsize"),
        // (`\@topnewpage` sets `\col@number` to 1, latex.ltx:20475: a `\maketitle` in the header calls no `\twocolumn`)
        T_CS!("\\let"),
        T_CS!("\\lx@maketitle@twocolumn"),
        T_CS!("\\@empty"),
        T_CS!("\\noindent"),
      ]);
      tokens.extend(header.unlist());
      tokens.extend([T_CS!("\\par"), T_END!(), T_CS!("\\par")]);
    }
    Ok(Tokens::new(tokens))
  });
  // LaTeX's `\maketitle` calls `\twocolumn[\@maketitle]` in two-column mode (latex.ltx's article.cls, IEEEtran.cls,
  // ieeeconf.cls:3589-3605), so a document that redefines `\twocolumn` adds its full-width block there: the ICRA/IROS
  // teaser figure under the title (`\let\oldtwocolumn\twocolumn \renewcommand\twocolumn[1][]{\oldtwocolumn[{#1}{…}]}`,
  // witness 2305.16369). The frontmatter's `\maketitle` makes the call (`\lx@maketitle@body`) with the title left out,
  // as the frontmatter carries it; a `\twocolumn` still the kernel's, or no macro (revtex's no-op), is not called.
  // Guard `perfect_kernel_batch80a::maketitle_calls_a_redefined_twocolumn`.
  Let!("\\lx@kernel@twocolumn", "\\twocolumn");
  DefMacro!("\\lx@maketitle@twocolumn", sub[_args] {
    let twocolumn = T_CS!("\\twocolumn");
    let redefined = matches!(lookup_meaning(&twocolumn), Some(Stored::Expandable(_)))
      && !x_equals(&twocolumn, &T_CS!("\\lx@kernel@twocolumn"));
    Ok(if redefined && x_equals(&T_CS!("\\if@twocolumn"), &T_CS!("\\iftrue")) {
      Tokens!(twocolumn, T_OTHER!("["), T_OTHER!("]"))
    } else {
      Tokens::default()
    })
  });
  // Perl: DefMacro('\onecolumn', '\par'); latex.ltx:20430-20437 `\global\@twocolumnfalse` (see `\twocolumn`).
  DefMacro!("\\onecolumn", "\\global\\@twocolumnfalse\\lx@panel@page@onecolumn\\par");
  DefMacro!("\\@onecolumna", "", locked => true);
  DefMacro!("\\@twocolumna", "", locked => true);

  // Style parameters from Fig. C.3, p.182
  DefRegister!("\\paperheight"     => Dimension!("11in"));
  DefRegister!("\\paperwidth"      => Dimension!("8.5in"));
  DefRegister!("\\textheight"      => Dimension!("550pt"));
  // (article's height at 10pt on letter paper, whatever the class, its paper and size: `declare_standard_class_page`)
  note_inexact_register(pin!("\\textheight"), 550 * 65536);
  DefRegister!("\\textwidth", Dimension!("345pt"),
    setter => sub[value, scope, _args] { layout_page::assign_text_width(value, scope); });
  DefRegister!("\\topmargin"       => Dimension::new(0));
  DefRegister!("\\headheight"      => Dimension::new(0));
  DefRegister!("\\headsep"         => Dimension::new(0));
  DefRegister!("\\footskip"        => Dimension::new(0));
  DefRegister!("\\footheight"      => Dimension::new(0));
  DefRegister!("\\evensidemargin"  => Dimension::new(0));
  DefRegister!("\\oddsidemargin"   => Dimension::new(0));
  DefRegister!("\\marginparwidth"  => Dimension::new(0));
  DefRegister!("\\marginparsep"    => Dimension::new(0));
  DefRegister!("\\columnwidth"     => Dimension!("6in"));
  DefRegister!("\\linewidth"       => Dimension!("6in"));
  // Perl L1050 `DefMacro('\baselinestretch' => '1')`, the kernel's
  // `\def\baselinestretch{1}` (latex.ltx:12619). A register here made
  // `\set@fontsize`'s `\edef\f@linespread{\baselinestretch}` keep the register
  // token, and its `\let\baselinestretch\f@linespread` then left a macro that
  // expands to itself (OXIDIZED_DESIGN_DIVERGENCES #288).
  DefMacro!("\\baselinestretch", "1");
  // \columnsep / \columnseprule / \mathindent registers live in
  // `latex_constructs_rust_only.rs` section 8 (Perl
  // `latex_base.pool.ltxml` L309-311).

  // \@ifl@t@r and the \@parse@version chain are defined earlier in this
  // file (above L4181); the previous duplicate TeX!() block here was dead
  // code overriding identical bodies.

  //======================================================================
  // C.5.4 The Title Page and Abstract
  //======================================================================
  // See frontmatter support in TeX.ltxml

  Let!("\\@title", "\\@empty");
  Let!("\\@shorttitle", "\\@empty");
  // What a package appends to `\title`, `\author` and `\date` (titling.sty:245-268's `\appendiargdef`), run with the
  // argument as stored (`\@title`, `\@author`, `\@date`): the kernel `\title` and `\author` are locked, so a binding
  // chains onto these instead; a class binding's own setter calls the slot with its argument too (revtex4, authblk). `\author` runs its slot before
  // `\lx@author@handed`/`\lx@author@trailing`, which read what follows the call (a raw class's second argument).
  DefMacro!("\\lx@title@after{}", "");
  // (a package's rewrite of the list in `\@author` before the names are read: espcrc's keyed addresses)
  DefMacro!("\\lx@author@before", "");
  DefMacro!("\\lx@author@after{}", "");
  DefMacro!("\\lx@date@after{}", "");
  // Perl (PR #2767): '\gdef\@shorttitle{#1}\gdef\@title{#2}
  //   \ifx.#1.\else\lx@add@toctitle{#1}\fi\lx@add@title{#2}'.
  // Rust-only: also \gdef the non-@ \shorttitle, which user styles reference
  // (e.g. arxiv.sty \hypersetup{pdftitle={\shorttitle}}; see \shortauthor note below).
  // Single logical line (here and below): a `\` + newline in a raw string is
  // a literal backslash + end-of-line = a spurious CONTROL-SPACE `\ ` in the
  // body (see the \maketitle note above; driver 1708.07027).
  DefMacro!("\\title[]{}",
    // The frontmatter copy is taken from the STORED macro (`\expandafter…
    // {\@title}`), not the raw `#2`: a `\def` inside the argument writes
    // `##` (latex.ltx:17214 `\gdef\@title{#1}` halves it once), and an
    // argument position does not halve, so the raw copy digested `\def\$##1…
    // {##2}` and a literal `#` reached the stomach — the RCS-keyword idiom
    // `\date{\def\$##1: ##2 ##3${##2}\$Revision: 3.1 $}` (ulineno.tex:16, 2
    // errors; Perl pool:1066 shares the raw copy). KNOWN_PERL_ERRORS #145.
    // Guard: `perfect_kernel_batch54::frontmatter_copies_the_halved_macro`.
    // 65a: a call the document body sealed off goes to the class's own `\title` (`sealed_class_call`); 68t: a call
    // inside the document's `{titlepage}` also runs the class's own printing `\title` there (`titlepage_class_call`).
    // S1 (frontmatter model M3): once the frontmatter has its copy, the stored tokens are stamped with an out-of-band
    // field provenance (`\lx@field@mark`, base_utilities.rs; no token added), so a print of `\@title` (or of titling's
    // `\thetitle`, set by the after-slot from it) is known for the title's ink (P2 witnesses 1605.00182, 2402.14614, 1603.09631, 1503.06457;
    // OXIDIZED_DESIGN #715). `\author` below does the same for `\@author`.
    // The class's (or a package's, or the document's) own `\title`, refused by the lock, still runs for its side effects
    // first, as `\author`'s does (`replay_class_setter`, OXIDIZED_DESIGN #482): the cvpr template's
    // `\renewcommand{\title}[1]{\titleold{#1}\newcommand{\thetitle}{#1}}` (cvpr.sty:596-597 and its renamed copies:
    // 2308.03900, 2409.09893, 2503.23679, 2410.13860 corl_2024.sty:382, 2407.18899 eccv.sty:240; in the preamble: 2510.03312,
    // 2511.06823), whose `\maketitlesupplementary` prints `\thetitle` (undefined:\thetitle); hepthesis.cls:217's
    // `\global\let\thetitle\@title` (0907.1044).
    r"\lx@sealed@class@call{title}{#1}{#2}{\lx@replay@class@setter{title}{#1}{#2}\gdef\@shorttitle{#1}\gdef\@title{#2}\if\relax\detokenize{#1}\relax\else\lx@add@toctitle{#1}\fi\expandafter\lx@add@title\expandafter{\@title}\lx@field@mark\gdef\@title{title}\expandafter\lx@title@after\expandafter{\@title}}",
    locked => true);
  // The class's own call (`sealed_class_call`) when the document body sealed this one off; else the kernel's.
  DefMacro!("\\lx@sealed@class@call{}{}{}{}", sub[(name, opt, arg, kernel)] {
    let name = name.to_string();
    Ok(sealed_class_call(&name, &opt, &arg, &kernel).unwrap_or(kernel))
  });
  DefPrimitive!("\\lx@sealed@class@run{}{}{}", sub[(name, opt, arg)] {
    sealed_class_run(&name.to_string(), opt, arg)
  });
  DefPrimitive!("\\lx@sealed@storing@run{}{}{}", sub[(name, opt, arg)] {
    sealed_storing_run(&name.to_string(), opt, arg)
  });
  // `\title` and `\author`, the kernel's or a binding's own, on a cover (`route_cover_setters`): at each call the
  // class's or the document's own where the lock refused one, else the setter itself, its arguments not yet read.
  DefMacro!("\\lx@cover@title", sub[_args] { Ok(Tokens!(cover_setter("title"))) });
  DefMacro!("\\lx@cover@author", sub[_args] { Ok(Tokens!(cover_setter("author"))) });
  DefMacro!("\\lx@cover@class@title[]{}", sub[(opt, arg)] {
    titlepage_class_call("title", opt, arg)
  });
  DefMacro!("\\lx@cover@class@author[]{}", sub[(opt, arg)] {
    titlepage_class_call("author", opt, arg)
  });
  DefPrimitive!("\\lx@titlepage@class@run{}{}{}", sub[(name, opt, arg)] {
    titlepage_class_run(&name.to_string(), opt, arg)
  });
  DefMacro!("\\lx@cover@label", sub[_args] {
    // (a note's text is set under the counter `\@mpfn` names, `begin_note_text`)
    let in_note = do_expand(T_CS!("\\@currentcounter"))? == do_expand(T_CS!("\\@mpfn"))?;
    Ok(Tokens!(T_CS!(if in_note { "\\lx@label" } else { "\\@gobble" })))
  });
  // A contact setter's own line on the cover (frontmatter_stores.rs `api_branch`).
  DefPrimitive!("\\lx@cover@print{}", sub[(call)] {
    let journal = begin_assignment_journal();
    let printed = cover_print(|| digest(call))?;
    if let Some(journal) = journal {
      note_printed_counts(&journal, false);
      journal.keep();
    }
    between_cover_marks(printed)
  });
  // The class's own setter printed on the cover (`cover_print`) is built between these two marks: empty
  // internal elements (`_Capture_`-suffixed, admitted anywhere by the model, model.rs `can_contain_sym`, so no paragraph
  // opens or closes for them; a stray one the core finalize drops), between which the print lies in document order —
  // elements and bare text alike. The print stays only on a cover that stays one: base_utilities.rs
  // `drop_cover_title_ink` removes it when the titlepage stops standing in for the document's `<ltx:title>`
  // (`\unwind@titlepage`, `demote_stranded_titlepage`, and at `\end{document}` `settle_cover_title_ink` in a document
  // left without a top-level `ltx:titlepage`). Rust-only, reverting as nothing.
  DefConstructor!("\\lx@cover@title@begin",
    sub[document, _args, _props] {
      if document.get_element().is_some() {
        document.insert_mark(COVER_TITLE_BEGIN, None)?;
      }
    },
    reversion => ""
  );
  DefConstructor!("\\lx@cover@title@end",
    sub[document, _args, _props] {
      if document.get_element().is_some() {
        document.insert_mark(COVER_TITLE_END, None)?;
      }
    },
    reversion => ""
  );
  // The author of the sectional unit the call stands in (`sealed_class_run`, user ruling 2026-10-11): an
  // `ltx:creator` among the unit's front matter (after its tags, title and earlier creators;
  // LaTeXML-structure.rnc:666), `#1` its label (`before`, `span.ltx_author_before` in HTML). Outside a sectional
  // unit there is none.
  DefConstructor!("\\lx@unit@creator{}{}", sub[document, args] {
    let save = document.float_to_element("ltx:creator", true)?;
    let unit = document.get_element();
    if let Some(unit) = unit.filter(|u| with(document::get_node_qname(u), |q| SECTIONAL_UNITS.contains(&q))) {
      let label = args[0].as_ref().map(ToString::to_string).unwrap_or_default();
      let mut attributes = HashMap::default();
      attributes.insert("role".to_string(), "author".to_string());
      if !label.trim().is_empty() {
        attributes.insert("before".to_string(), label);
      }
      let mut creator = document.open_element("ltx:creator", Some(attributes), None)?;
      document.open_element("ltx:personname", None, None)?;
      if let Some(name) = &args[1] {
        document.absorb(name, None)?;
      }
      document.close_element("ltx:personname")?;
      document.close_element("ltx:creator")?;
      let front = ["ltx:tags", "ltx:title", "ltx:toctitle", "ltx:creator"];
      if let Some(mut body) = unit
        .get_child_elements()
        .into_iter()
        .find(|c| *c != creator && !with(document::get_node_qname(c), |q| front.contains(&q)))
      {
        creator.unlink();
        body.add_prev_sibling(&mut creator)?;
      }
    }
    if let Some(save) = save {
      document.set_node(&save);
    }
  });
  DefMacro!("\\@date", "\\@empty");
  DefMacro!(
    "\\date{}",
    r"\def\@date{#1}\expandafter\lx@add@date@halved\expandafter{\@date}\expandafter\lx@date@after\expandafter{\@date}"
  );
  DefMacro!(
    "\\lx@add@date@halved{}",
    r"\lx@add@date[role=creation,name={\@ifundefined{datename}{}{\datename}}]{#1}"
  );
  // Springer Nature and other templates' marker; sn-jnl's own `\equalcont{<note>}` is its binding's (sn_jnl_cls.rs).
  def_macro_noop("\\equalcont")?;
  // NOTE: a `\person@thanks` constructor used to live here (a port of a since-
  // removed Perl construct). Current Perl handles an author's `\thanks` via
  // \lx@personname's beforeDigest (Let \thanks → \lx@add@thanks; see
  // base_utilities.rs), which routes to \lx@annotate@frontmatter@now and
  // applies the `\lx@contact@thanks@name` default ("Thanks: "). The stale
  // constructor produced a bare <contact role=thanks> with no name and is
  // removed.

  // `\thanksref{key}` — common in author-block / affiliation styles
  // (revtex, ifacconf, elsart, etc.). Each class typically defines a
  // version that emits a footnote-style mark. Round-34 surpass-Perl:
  // render as superscript so the marker reaches the author block
  // (Perl OmniBus L257 also gobbles to Tokens()). Witnesses:
  // arXiv:2507.06392 / .09311 (ifacconf.cls, whose binding has its own).
  DefMacro!("\\thanksref{}", "\\textsuperscript{#1}");

  // NOTE: the `\cprime` / `\Cprime` / `\cdprime` / `\Cdprime` Cyrillic
  // transliteration family used to live here, which kept a non-Perl definition
  // in a file that mirrors `latex_constructs.pool.ltxml` byte-for-byte. They are
  // not LaTeX kernel commands at all — they belong to `mathscinet.sty` (AMS, in
  // the amsrefs bundle), now bound at
  // `latexml_package/src/package/mathscinet_sty.rs`, which all three witnesses
  // (arXiv:2508.13753 / .20226 / 2509.07628) actually load. An always-on stub
  // for `.bib`-borne use in a document loading no package was tried in
  // `latex_constructs_rust_only.rs` and retracted 2026-07-27 — see the
  // retraction comment there for why it is no longer needed.

  // `\polhk{char}` — Polish hook (ogonek) accent. Its real home is
  // `mathscinet.sty` L111-113 (NOT tipa.sty, as this comment said before the
  // source was read), where every encoding branch defines it as the kernel
  // accent `\k` — and `mathscinet_sty.rs` binds it that way. This identity stub
  // stays as the fallback for a document that uses `\polhk{a}` without loading
  // the package (bibliographies do), so the bare char still shows.
  // Witnesses: 2 papers in Stage-15 v3.
  def_macro_identity("\\polhk{}")?;
  // \@personname (now \lx@personname) and the ltx:personname sanitize Tag
  // moved to base_utilities.rs (Perl PR #2767: Base_Utility.pool.ltxml).

  DefConstructor!("\\and", " and ");

  DefMacro!("\\lx@author@sep", "\\qquad");
  DefMacro!("\\lx@author@conj", "\\qquad");

  DefMacro!("\\@author", "\\@empty");
  DefMacro!("\\@shortauthor", "\\@empty");
  // \shortauthor / \shorttitle: many journal classes (mnras, arxiv,
  // ICML, NeurIPS templates) reference \shortauthor in
  // \hypersetup{pdfauthor=...} and similar before \author has run.
  // Without an initial definition, the reference errors out. (Rust-only; Perl
  // PR #2767 only pre-defines the @-forms. Driver: 2406.14142 arxiv.sty L64
  // `\hypersetup{pdfauthor={\shortauthor}}` before \author fires.) The bare
  // forms are ALIASES of the @-forms, and `\title`/`\author` set only the
  // @-forms as Perl does (latex_constructs.pool.ltxml:1060/1077): the earlier
  // `\gdef\shorttitle{#1}` inside `\title` clobbered a class's own
  // `\def\shorttitle#1{…}` (gaceta.cls:744) into a 0-arg macro, so the later
  // `\shorttitle{RUNNING HEAD}` left its argument to typeset as a `<para>`
  // before the frontmatter (gaceta/plantilla-articulo-suelto, RUST-ONLY).
  // Guard: `perfect_kernel_batch56::a_class_shorttitle_survives_the_kernel_title`. Kernel stubs
  // (`DefinitionOrigin::Stub`), since latex.ltx has neither name: the document's own `\newcommand{\shorttitle}{…}`
  // defines it, where the refused definition left `\title[\shorttitle]{…}` setting `\@shorttitle` to the alias of
  // itself (Fatal `Timeout:Recursion`: 1105.4905, 0909.2464). Guard
  // `perfect_kernel_batch66d::shorttitle_is_the_documents_own`.
  with_origin(DefinitionOrigin::Stub, || -> Result<()> {
    DefMacro!("\\shortauthor", "\\@shortauthor");
    DefMacro!("\\shorttitle", "\\@shorttitle");
    Ok(())
  })?;
  // Perl (PR #2767): '\def\@shortauthor{#1}\def\@author{#2}\lx@add@authors{#2}'.
  // 59d: `\lx@author@flush`/`\lx@author@handed` hand each call's author-block tail to the creators it
  // made, `\lx@author@tail` the last call's at `\maketitle` (frontmatter_stores.rs).
  // 56fl: `\lx@add@authors@adaptive` appends when a raw class redefined
  // `\author`, and `\lx@author@trailing` absorbs the class's surplus argument
  // (base_utilities.rs, OXIDIZED_DESIGN #253); both are no-ops otherwise.
  // 64k: the class's own `\author`, refused by the lock, still runs for its flags and stores (`replay_class_setter`).
  // 65a: a call the document body sealed off goes to the class's own `\author`, output kept (`sealed_class_call`).
  DefPrimitive!("\\lx@replay@class@setter{}{}{}", sub[(name, opt, arg)] {
    replay_class_setter(&name.to_string(), opt, arg)?;
  });
  // A `\let` copy of such a setter taken before the class's definition was refused (state.rs `setter_as_copied`):
  // its body runs as the setter stood then, without that refusal's records — no replay, the authors replaced, no
  // sealed-off redirect (tocbase.cls:647-677, 1811.06821; OXIDIZED_DESIGN_DIVERGENCES #1078).
  DefPrimitive!("\\lx@setter@as@copied{}{}", sub[(name, body)] {
    let _hidden = HiddenRefusal::new(&name.to_string());
    Ok(vec![digest(body)?])
  });
  // the end of a replayed setter's body, in its own group: what it first defined there (`replay_class_setter`)
  DefPrimitive!("\\lx@replay@capture", {
    let mut meanings = top_frame_new_meanings();
    // …and the body's own stores it set here (`defined_stores`), new or not — the lock's drop defined them empty
    // (state.rs; afthesis.cls:520 `\def\author#1{\def\auth@r{#1}}`): the one holding the argument stays, as the
    // `\gdef`ed ones do (`note_replay_records`)
    let body_stores = REPLAY_BODY_STORES.with(|c| c.borrow().clone());
    for (key, meaning) in top_group_frames_meanings(1) {
      if body_stores.contains(&key) && !meanings.iter().any(|(k, _)| *k == key) {
        meanings.push((key, meaning));
      }
    }
    REPLAY_CAPTURED.with(|c| *c.borrow_mut() = meanings);
  });
  // the end of a replayed begin code, in the body's own group: what it bound in its plain groups, new or changed
  // (`replay_class_begin_code`)
  DefPrimitive!("\\lx@replay@capture@changes", {
    let base = lookup_int("lx_replay_body_depth").max(0) as usize;
    let meanings = top_group_frames_meanings((get_frame_depth() + 1).saturating_sub(base));
    REPLAY_CAPTURED.with(|c| *c.borrow_mut() = meanings);
    replay_boxes::body_starts_here()
  });
  // the replay group's inert frontmatter: each entry point a local no-op taking the same arguments
  DefPrimitive!("\\lx@replay@inert", {
    // the class's own helper that its setter's body calls by the store's name (`class_store_helper`)
    if let Some((store, helper)) = REPLAY_HELPER.with(|c| c.borrow_mut().take()) {
      assign_internal(TableName::Meaning, meaning_key(&store), helper, Some(Scope::Local));
    }
    inert_frontmatter()?;
  });
  DefMacro!("\\author[]{}",
    r"\lx@sealed@class@call{author}{#1}{#2}{\lx@replay@class@setter{author}{#1}{#2}\lx@author@flush\def\@shortauthor{#1}\def\@author{#2}\lx@author@before\lx@author@box\lx@author@keys@from\expandafter\lx@add@authors@adaptive\expandafter{\@author}\lx@author@keys{#1}\lx@field@mark\def\@author{author}\expandafter\lx@author@after\expandafter{\@author}\lx@author@handed\lx@author@trailing}",
    locked => true);
  // Kernel fallback for `\inst{n}`, the superscript affiliation mark. Perl
  // has no global `\inst`: Base_Utility.pool.ltxml:549 says a class "typically
  // would `\let\inst`" to `\lx@request@frontmatter@annotation`, and leaves it
  // to the class. Classes that define `\inst` only inside the title-box scope
  // where `\@author` is expanded (bfhsciposter.cls:445,476 `\cs_set_eq:NN
  // \inst \__ptxcd_inst:n` inside `\ptxcd_poster_setup_title_box:`;
  // beamerbasetitle.sty:148/233 likewise) never reach our `\author`, which
  // digests the author content at once — witness bfh-ci/DEMO-BFHSciPoster
  // logged `undefined:\inst` (Perl too; SURPASS, KNOWN_PERL_ERRORS #201).
  // The fallback is NOT a kernel-global definition: it lives in
  // `\lx@author@withinst` (base_utilities.rs), a group around the author
  // content only — Perl's `\lx@author@withsup` idiom. A global
  // `\providecommand` pre-existed for the whole document and silently
  // blocked a class's `\newcommand\inst` (ptptex.cls:616 STORES the
  // affiliation with it), which then typeset into the body ahead of
  // `\maketitle` and pushed the frontmatter after it (manptp).

  DefPrimitive!("\\lx@authors@oneline", {
    if lookup_mapping("DOCUMENT_CLASSES", "ltx_authors_multiline").is_none() {
      AssignMapping!("DOCUMENT_CLASSES", "ltx_authors_1line" => true);
    }
  });
  DefPrimitive!("\\lx@authors@multiline", {
    if lookup_mapping("DOCUMENT_CLASSES", "ltx_authors_1line").is_none() {
      AssignMapping!("DOCUMENT_CLASSES", "ltx_authors_multiline" => true);
    }
  });
  Let!("\\ltx@authors@oneline", "\\lx@authors@oneline");
  Let!("\\ltx@authors@multiline", "\\lx@authors@multiline");

  DefMacro!(
    "\\@add@conversion@date",
    "\\lx@add@date[role=conversion]{\\today}"
  );

  // Perl: latex_constructs.pool.ltxml L1128-1129
  // In case \@maketitle defines \And/\AND — we can't emulate that, so map them to \and
  // for and_split to properly separate authors.
  Let!("\\And", "\\and");
  Let!("\\AND", "\\and");

  // SURPASS-PERL (OXIDIZED_DESIGN #124, KNOWN_PERL_ERRORS #90): recover content
  // a document injects into the title via `\g@addto@macro\@maketitle{…}`.
  // LaTeXML redefines `\maketitle` to deposit its own captured frontmatter and
  // then discards `\@maketitle` wholesale (`\global\let\@maketitle\relax`, with
  // the source comment "we can't yet emulate that"), so a teaser figure appended
  // to `\@maketitle` — and its `\label` — were silently dropped by BOTH engines.
  //
  // Two pieces: (1) predefine `\@maketitle` EMPTY so `\g@addto@macro` appends
  // cleanly (LaTeXML never reimplements the title *layout*, so `\@maketitle` is
  // otherwise undefined and appending to it warns "not expandable" and leaves a
  // self-reference); (2) `\lx@deposit@maketitle` deposits its accumulated content
  // in a title-neutralized group (nulling `\@title`/`\@author`/`\@date`/`\@thanks`
  // so the rare class that stuffs real title-layout into `\@maketitle` does not
  // double-print the title; the common case holds only the injected content).
  // The `\ifx…\@empty` guard makes this a no-op for the vast majority of papers.
  // Witness arXiv:2506.23854 (html_feedback#4281).
  // (3) It holds one marker, `\lx@kernel@maketitle`, empty here: where LaTeX's own `\@maketitle` stands. A title-page
  // run (`title_page_print_tokens`) puts article.cls's page there, so a document's or a raw file's addition to LaTeX's
  // `\@maketitle`, or a `\let` copy of it, runs as written around it (TP1, OXIDIZED_DESIGN_DIVERGENCES #953).
  DefMacro!("\\lx@kernel@maketitle", "");
  DefMacro!("\\@maketitle", "\\lx@kernel@maketitle");
  // The title-page reading's marks (`title_page_reading`), each printing nothing: where `\@title` and `\@author`
  // begin, where what a document appended to `\@author` and the class's `\@maketitle` begin and end (read where they
  // stand, by their definitions: [`title_page_mark`]); the `\and` family where `\@author` prints, and article.cls's
  // stand-in and the class's `\@maketitle` running, noted as they are digested.
  DefConstructor!("\\lx@title@page@title", "");
  DefConstructor!("\\lx@title@page@author", "");
  DefConstructor!("\\lx@title@page@tail", "");
  DefConstructor!("\\lx@title@page@tail@end", "");
  DefConstructor!("\\lx@title@page@block@begin", "");
  DefConstructor!("\\lx@title@page@block@end", "");
  // (LaTeX's own `\@maketitle` and its marker, and the marks, kept as defined here: read by identity, not by name)
  let defined = |cs: &str| lookup_definition(&T_CS!(cs)).ok().flatten();
  KERNEL_TITLE_DEFS.set(Some(KernelTitleDefs {
    maketitle: defined("\\@maketitle"),
    marker:    defined("\\lx@kernel@maketitle"),
    marks:     [
      (defined("\\lx@title@page@title"), INK_TITLE),
      (defined("\\lx@title@page@author"), INK_AUTHOR),
      (defined("\\lx@title@page@tail"), INK_TAIL),
      (defined("\\lx@title@page@tail@end"), INK_TAIL_END),
      (defined("\\lx@title@page@block@begin"), INK_BLOCK),
      (defined("\\lx@title@page@block@end"), INK_BLOCK_END),
    ],
  }));
  DefPrimitive!("\\lx@title@page@marks", {
    enter_title_page_marks();
  });
  DefPrimitive!("\\lx@title@page@family", {
    title_page_reading::note_family();
  });
  DefPrimitive!("\\lx@title@page@stand@in", {
    title_page_reading::note_stand_in();
  });
  DefPrimitive!("\\lx@title@page@block", {
    title_page_reading::note_block();
  });
  DefPrimitive!("\\lx@title@page@beside", {
    title_page_reading::note_beside_block();
  });
  DefMacro!("\\lx@title@page@field", sub[_args] { Ok(title_page_reading::title_read()) });
  // `\lx@captured@stores` nulls, inside the deposit group, every store K11
  // handed to the frontmatter at this `\maketitle` (`frontmatter_stores.rs`
  // redefines it once a raw class's stores are rerouted), so a kept
  // `\@maketitle` deposits only what the frontmatter does not carry
  // (bfhthesis's degree/advisor block beside its captured `\@institution`; an
  // affiliation store with no author to carry it).
  DefMacro!("\\lx@captured@stores", "");
  // The stores of a frontmatter ENVIRONMENT the class renewed and the lock kept
  // (sect08.rs `record_dropped_environment_stores`): given and empty here too.
  DefMacro!("\\lx@dropped@env@stores", "");
  // The class's own records of the values its refused `\title`/`\author` setters were given (`note_replay_records`),
  // given and empty here too: each recorded part is taken out of its macro, locally, and the rest of the macro stays.
  DefMacro!("\\lx@replay@records", sub[_args] {
    let Some(Stored::VecDequeStored(records)) = lookup_value("lx_replay_records") else {
      return Ok(Tokens::default());
    };
    for record in &records {
      let Stored::VecDequeStored(pair) = record else { continue };
      let (Some(Stored::String(name)), Some(Stored::Tokens(part))) = (pair.front(), pair.get(1)) else {
        continue;
      };
      let cs = T_CS!(with(*name, ToString::to_string));
      let Some(Stored::Expandable(d)) = lookup_meaning(&cs) else { continue };
      // a macro that has since taken an argument is not the token list the record was taken from (its delimiters, which
      // take none, stay: `\affiliations_`)
      if no_argument_parameter_text(&d).is_none() {
        continue;
      }
      let body: Vec<Token> = match d.get_expansion() {
        Some(ExpansionBody::Tokens(body)) => body.unlist_ref().to_vec(),
        _ => continue,
      };
      let part = part.unlist_ref();
      if part.is_empty() || body.len() < part.len() {
        continue;
      }
      // (its `nth` match, `note_title_page_part`: the line it was read from, of two lines alike; review revQA61D1)
      let nth = match pair.get(2) {
        Some(Stored::Int(nth)) => usize::try_from(*nth).unwrap_or(0),
        _ => 0,
      };
      let mut matches = body.windows(part.len()).enumerate().filter(|(_, w)| *w == part).map(|(at, _)| at);
      let Some(first) = matches.next() else { continue };
      let at = if nth == 0 { first } else { matches.nth(nth - 1).unwrap_or(first) };
      let (mut head, mut tail) = (&body[..at], &body[at + part.len()..]);
      // a note left empty goes with its text: `\footnote{KW: \@keywords}` with the keywords' label and store taken
      // out (review probe `fn`) is no note in the PDF, whose footnote showed the keywords
      if let ([.., note, open], [close, ..]) = (head, tail)
        && open.get_catcode() == Catcode::BEGIN
        && close.get_catcode() == Catcode::END
        && [T_CS!("\\footnote"), T_CS!("\\footnotetext"), T_CS!("\\thanks")].contains(note)
      {
        let text_only = *note == T_CS!("\\footnotetext");
        head = &head[..head.len() - 2];
        tail = &tail[1..];
        // (and the mark of an emptied `\footnotetext`, `\footnotemark\footnotetext{KW: \@keywords}`: review probe
        // `fnx` left an empty `ltx:note` of role footnotemark)
        if text_only {
          let mut end = head.len();
          while end > 0 && head[end - 1].get_catcode() == Catcode::SPACE {
            end -= 1;
          }
          if end > 0 && head[end - 1] == T_CS!("\\footnotemark") {
            head = &head[..end - 1];
          }
        }
      }
      let mut rest = head.to_vec();
      rest.extend_from_slice(tail);
      let mut emptied = (*d).clone();
      emptied.expansion = (!rest.is_empty()).then(|| ExpansionBody::Tokens(Tokens::new(rest)));
      emptied.plan = std::cell::OnceCell::new();
      assign_meaning(&cs, Stored::Expandable(Rc::new(emptied)), None);
    }
    Ok(Tokens::default())
  });
  // What the deposit below builds is the class's title page by provenance (`\lx@deposit@end` marks it), which a late
  // abstract's placement reads: it is that abstract's cover, whatever its typography (pnastwo's `\@contributor` line,
  // 1404.2263; OXIDIZED_DESIGN_DIVERGENCES #903). Rust-only, reverting as nothing.
  DefConstructor!("\\lx@deposit@begin",
    sub[document, _args, _props] {
      begin_deposit_provenance(document)?;
    },
    reversion => ""
  );
  DefConstructor!("\\lx@deposit@end",
    sub[document, _args, _props] {
      end_deposit_provenance(document)?;
    },
    reversion => ""
  );
  // What an `\insert` sets inside the deposit goes to the page foot (tex_inserts.rs): the late abstract's cover passes
  // it over (OXIDIZED_DESIGN_DIVERGENCES #903). Rust-only, reverting as nothing.
  DefConstructor!("\\lx@deposit@insert@begin",
    sub[document, _args, _props] {
      begin_deposit_insert(document)?;
    },
    reversion => ""
  );
  DefConstructor!("\\lx@deposit@insert@end",
    sub[document, _args, _props] {
      end_deposit_insert(document)?;
    },
    reversion => ""
  );
  // The class prints its title page here, from a trigger of its own that runs no `\maketitle` of ours (FIDELITY_CHARTER
  // §4, every residual loss counted; OXIDIZED_DESIGN_DIVERGENCES #953 "107d"): elsarticle's `\end{frontmatter}`
  // (elsarticle.cls:1303 `\newenvironment{frontmatter}{}{\maketitle}`, an empty primitive in the binding; 2312.03765),
  // a `\maketitle` a raw class appends to `\document` (cup-journal.cls:1014 `\g@addto@macro{\document}{\maketitle}`,
  // which our `\document` refuses; 2207.13252, 2603.00371). What it prints is noted for the title-page check
  // only — no deposit, no net, nothing typeset — and only when no `\maketitle` noted a print (a later one supersedes it,
  // as a second `\maketitle` does).
  DefPrimitive!("\\lx@note@title@page", {
    digest_raw_setter_calls()?;
    if !title_page_noted() {
      note_title_page_print()?;
    }
  });
  // A primitive, not a macro: the deposit is digested first and kept only
  // when it produced content. A class whose `\@maketitle` typesets nothing
  // but captured stores (ptptex, every field in the frontmatter) yields
  // empty centred paragraphs and a page break — dropped; bfhthesis's
  // degree/advisor block beside its captured `\@institution` is kept.
  DefPrimitive!("\\lx@deposit@maketitle", {
    // (what the document gave the raw setters before this title page: the check's third source, read in this state)
    digest_raw_setter_calls()?;
    note_title_block()?;
    // What the class's title page prints, decided by TeX: the speculative sentinel runs (frontmatter_stores.rs
    // `before_title_page_runs`), made in the state the deposit and the replay below meet.
    crate::frontmatter_stores::before_title_page_runs()?;
    // (and what the whole title page prints, in that state: its words, checked against the output's; and whether it
    // prints the title block here, which `\lx@text@before@title` reads)
    let prints = note_title_page_print()? && !fm_class_prints_title_at_setters();
    AssignValue!("lx_maketitle_prints_title" => prints, Some(Scope::Global));
    // Which title-page runs are kept, for the off-table stores no kept run typeset (`\lx@store@untypeset`,
    // frontmatter_stores.rs).
    AssignValue!("lx_title_page_deposit_kept" => false, Some(Scope::Global));
    AssignValue!("lx_title_page_replay_kept" => false, Some(Scope::Global));
    // (a field emptied for printing still gives its value where the title page reads a number from it, in both runs)
    let _operands = OperandValues(set_operand_values(
      crate::frontmatter_stores::deposit_operand_values()?,
    ));
    let mut out = Vec::new();
    let mut inserts = Vec::new();
    run_title_page_deposit(title_page_deposit_tokens(&[]), &mut out, &mut inserts)?;
    // A class that redefined `\maketitle` ITSELF (ryethesis.cls:282, wsemclassic,
    // exam-n, coverpage — the body lays out degree/program/university fields the
    // frontmatter API never sees) had its body dropped by the lock; the dropped
    // definition is kept as `\lx@dropped@maketitle` (state.rs). Run it the way the
    // `\@maketitle` deposit runs: in a group, the title/author/date/thanks nulled
    // (the frontmatter already carries them — no duplication) and their setters
    // relaxed (ukbill.cls:497 typesets `\textbf{\title}` where `\@title` was meant;
    // memoir's two-argument `\title` ate the deposit's braces — "Attempt to close
    // boxing group", immigration-bill), `\@maketitle` relaxed
    // (no second deposit) or left to it (`maketitle_left_to_replay`),
    // not re-entrant, kept only when it
    // typesets something. Argument-free bodies only (or a plain `[<options>]`): a `\maketitle#1` would
    // read the kernel's own continuation as its argument. A body that builds
    // only a shipout picture or boxes yields nothing and is dropped. Surpass
    // (Perl drops the class body, State.pm:502-517); OXIDIZED_DESIGN #265.
    // Guard `perfect_kernel_batch56::class_maketitle_body_deposits_its_fields`.
    // Replay only a body whose vocabulary exists here: every control sequence it
    // would run must be defined at deposit time (`body_vocabulary_is_defined`; a
    // no-op's arguments are skipped, and a defined macro whose own expansion needs
    // a missing internal still reports it, softly). A derivative class whose body leans on
    // internals our binding of its base class does not provide (resphilosophica.cls
    // :331 over the amsart binding: `\@setcopyright`, `\andify`, `\@maketitle@hook`)
    // would otherwise error and leave groups open — the backfire that retired an
    // earlier generic replay. A helper the body defines before using it counts as defined
    // (since 61o; uiucthesis.cls:134-147). Argument-free bodies only (`title_page_replay_tokens`).
    // Not re-entrant: a class body that calls `\maketitle` again reaches the
    // kernel `\maketitle` (locked), whose deposit must not run the body twice.
    // (`\maketitle` itself is NOT redefined here — it is locked, and the lock
    // would record that redefinition as the dropped body.)
    // (an `\@maketitle` left to the replay, as it was before the replay: the class's `\maketitle` may relax it after
    // running it, iaus.cls:847 `\global\let\@maketitle\relax`)
    let left_to_replay = maketitle_left_to_replay();
    // (and it is a deposit of its own there, whose material the replay hands back: `\lx@title@block`)
    let is_block = left_to_replay && maketitle_parameters() == MaketitleParameters::None;
    if left_to_replay {
      Let!("\\lx@saved@maketitle", "\\@maketitle");
    }
    let set = if is_block && replay_misses_block()? {
      mouth::tokenize_internal(FIELDS_SET).unlist()
    } else {
      Vec::new()
    };
    cited_title::take_block_run();
    let mut replay_dropped = false;
    let mut block = None;
    if let Some(replay) = title_page_replay_tokens(&set) {
      // The replay is speculative — the body runs with its fields emptied, a
      // state the class never faces — so its diagnostics are held and are the
      // document's only if the replay is kept. A replay that raises an error is
      // dropped with them: pos.sty:88 (bundled with the paper) keeps its authors
      // in an expl3 seq that the locked `\author` never fills, and its
      // `\printAuthors` (:171-190) pops the empty seq inside `\bool_do_until:nn`
      // and expands the `\q_no_value` quark — "Token \q_no_value expands into
      // itself!" ×2 in 20 papers of arXiv 2605 (2605.02049) and 154 of 2606
      // (aaskaiid.sty too). Perl never replays (State.pm:502-517).
      let hold = util::logger::DiagnosticsHold::begin();
      let start = TitleRunStart::take();
      // A hard error still propagates on purpose (Fatal stays
      // Fatal): only a resource Fatal of the conversion or a binding's own gets here — an undefined internal
      // is a soft `Error:undefined` inside the digest, a runaway limit is the replay's (`TitleRunStart`).
      REPLAYED_FOOTNOTE_MARK.take();
      let (body, body_inserts) = replaying(|| digest(noting_the_footnote_mark(replay)));
      let footnote_mark = REPLAYED_FOOTNOTE_MARK.take();
      block = cited_title::take_block_run();
      let ran_away = start.ran_away(body.is_err())?;
      let body = match body {
        Ok(body) => body,
        Err(_) if ran_away => Digested::default(),
        Err(err) => {
          hold.commit();
          return Err(err);
        },
      };
      let errors = hold.errors_raised();
      let first = first_held_error(&hold);
      // (it missed the title block TeX runs, its fields read as set too)
      let astray = is_block && block.is_none();
      if errors > 0 || ran_away || astray {
        // Its errors go, with the stubs standing in for them. The groups an error left open stay: a class
        // may leave one open on purpose (oegatb.cls:160-176 `spacing`, closed by its `\AtEndDocument`).
        hold.discard();
        replay_dropped = true;
        Info!(
          "ignore",
          "\\maketitle",
          if ran_away {
            s!("The \\maketitle body was not replayed: with its title fields in the frontmatter it ran away")
          } else if errors == 0 {
            s!(
              "The \\maketitle body was not replayed: with its title fields in the frontmatter it left out \\@maketitle"
            )
          } else {
            s!("The \\maketitle body was not replayed: with its title fields in the frontmatter it raised {errors} error(s){first}")
          }
        );
      } else {
        hold.commit();
        // Kept only when it shows something: KOMA's emptied title page (scrreprt, scrbook,
        // `scrartcl[titlepage]`) and boek/rapport typeset only `\noindent`, skips and `\par`. (What its `\insert`s
        // set is kept after it either way.)
        if typesets_content(&body) || body_inserts.iter().any(typesets_content) {
          AssignValue!("lx_title_page_replay_kept" => true, Some(Scope::Global));
        }
        inserts.extend(body_inserts);
        if typesets_content(&body) {
          out.push(body);
        }
        if let Some(mark) = footnote_mark {
          keep_the_footnote_mark(mark, set.is_empty())?;
        }
      }
    }
    // (of a replay that was dropped, the title block it ran stays; one it never reached is deposited after all:
    // `\@maketitle` as it was before the replay, given `{}` for its arguments)
    if let Some(block) = block {
      if let Some(report) = block.report {
        report.write();
      }
      if replay_dropped {
        out.extend(block.boxes);
      }
    } else if left_to_replay && replay_dropped {
      run_title_page_deposit(
        title_page_fallback_deposit_tokens(),
        &mut out,
        &mut inserts,
      )?;
    }
    // (the kept title page, between the marks of its provenance)
    if !out.is_empty() {
      out.insert(0, digest(Tokens!(T_CS!("\\lx@deposit@begin")))?);
      out.push(digest(Tokens!(T_CS!("\\lx@deposit@end")))?);
    }
    // What its `\insert`s set goes after it, a vertical list of its own (tex.web §1100): out of the paragraph the
    // `\insert` stood in, ahead of the title page's next line (OXIDIZED_DESIGN_DIVERGENCES #903).
    if !inserts.is_empty() {
      out.push(digest(Tokens!(T_CS!("\\par")))?);
      out.extend(inserts);
    }
    Ok(out)
  });

  // the end of a replayed `\maketitle`, in its own group: the footnote mark it leaves in force
  DefPrimitive!("\\lx@replay@footnote@mark", {
    REPLAYED_FOOTNOTE_MARK.set(lookup_definition_stored(&T_CS!("\\thefootnote"))?);
  });

  // The class's `\@maketitle` where its replayed `\maketitle` runs it (`cited_title::TITLE_BLOCK`).
  DefPrimitive!("\\lx@title@block", {
    let mut out = Vec::new();
    let mut inserts = Vec::new();
    let report =
      cited_title::in_title_block(|block| run_title_page_deposit(block, &mut out, &mut inserts))?;
    out.extend(inserts);
    cited_title::note_block_run(&out, report);
    Ok(out)
  });
  DefMacro!("\\lx@cited@title", sub[_args] { Ok(cited_title::cited_title()) });
  // (protected, as LaTeX's `\thanks` is robust: a `\MakeUppercase` around the note would change `\thefootnote`)
  DefMacro!("\\lx@replay@thanks", sub[_args] { Ok(Tokens!(cited_title::replay_thanks())) }, protected => true);
  // A field read as set, which prints nothing ([`FIELDS_SET`]).
  DefMacro!("\\lx@held@field", "\\@empty");
  // LaTeX's `\maketitle` called from the class's in the replay: its `\@maketitle` alone, the frontmatter being made.
  DefMacro!("\\lx@replay@maketitle", "\\@maketitle");
  // LaTeX's `\maketitle` as a speculative run of the class's title page runs it (`title_page_print_tokens`): its
  // `\@maketitle`, in a group (article.cls:191-207), then the authors' notes
  // (`\lx@print@thanks`): article.cls's `\maketitle` runs `\@thanks` after it. Only the title-page check's run
  // (`note_title_page_print`) flushes them, where `\thanks` appends to `\@thanks` as latex.ltx's does; the net's runs
  // print a note in place (`\@firstofone`), and run nothing here.
  DefMacro!(
    "\\lx@print@maketitle",
    r"\begingroup\@maketitle\lx@print@thanks\endgroup"
  );
  DefMacro!("\\lx@print@thanks", "");
  // …with the class's own `\@author` that the kernel's or a binding's `\author` replaced (`keep_class_author_reader`),
  // locally: pdflatex's title page prints that one.
  DefPrimitive!("\\lx@class@author@reader", {
    if let Some(reader) = lookup_value(CLASS_AUTHOR_READER) {
      assign_meaning(&T_CS!("\\@author"), reader, Some(Scope::Local));
    }
  });

  // Doesn't produce anything (we're already inserting frontmatter),
  // But, it does make the various frontmatter macros into no-ops.
  // Locked: raw TeX packages (e.g., nips_2017.sty) may \renewcommand{\maketitle}, but
  // LaTeXML's frontmatter handling must take precedence. Perl achieves this by having
  // the compiled binding override raw TeX; we use `locked` to prevent raw overwrite.
  // NOTE: this body MUST be on one logical line with NO `\` line-continuations.
  // In a Rust raw string `\` + newline is a literal backslash followed by an
  // end-of-line, which the LaTeXML tokenizer reads as a CONTROL-SPACE `\ ` in
  // the macro body. That is normally harmless (it digests as a space), but a
  // document that (mis)redefines control-space — e.g. 1708.07027's
  // `\def\<eol>case#1#2{…}`, where the line break after `\def\` makes it
  // `\def\ case#1#2{…}` and `\ ` becomes a 2-arg macro — then has `\maketitle`'s
  // body invoke the corrupted `\ `, derailing the whole frontmatter into a
  // `\@maketitle`-undefined / XMApp-in-empty cascade. Perl builds this body by
  // string concatenation (no `\`+eol), so its `\maketitle` has no control-space
  // and is robust. Keep it single-line here to match.
  //
  // `\lx@store@defaults` (frontmatter_stores.rs) first hands a raw class's
  // creator-annotating and creator-making title-page stores, and the class
  // defaults of the others, to the frontmatter, read once here as `\@maketitle`
  // reads them (the others were handed on as the document set them).
  // `\lx@deposit@maketitle` runs after `\lx@frontmatterhere` (so injected content
  // lands right after the title) and before `\global\let\@maketitle\relax` (while
  // `\@maketitle` still holds its content).
  // A class whose own `\maketitle` takes `[<options>]` (uni-titlepage.sty:97
  // `\renewcommand*{\maketitle}[1][]{…\TitleOptions{##1}…}`, 13 manuals; KOMA's
  // `[<page number>]`) had its body dropped by the lock, and the options leaked
  // into the text as a paragraph. The kernel `\maketitle` reads them for the
  // dropped body, as the class's own would, and the deposit replays the body
  // with them (batch 56he). Only when that body takes a plain optional argument.
  // `\maketitle` is only this dispatcher: bindings extend `\lx@maketitle@body`
  // (Perl's `AddToMacro('\maketitle', …)` in article/report/book), since tokens
  // appended here would stand between the peek and the document's `[`.
  DefConditional!("\\iflx@maketitle@options", { dropped_maketitle_takes_options() });
  DefMacro!(
    "\\maketitle",
    r"\iflx@maketitle@options\expandafter\lx@maketitle@peek\else\expandafter\lx@maketitle@body\fi",
    locked => true
  );
  DefMacro!("\\lx@maketitle@peek", r"\@ifnextchar[\lx@maketitle@withopt\lx@maketitle@body");
  DefMacro!("\\lx@maketitle@withopt[]", r"\def\lx@maketitle@opts{[#1]}\lx@maketitle@body");
  // Inside a deposit the frontmatter setters only set the field a class body
  // reads, as the class's own setters would: uni-titlepage's `title=` key runs
  // `\title{…}` and `\usenonemptytitleelement{title}` reads `\@title`. A bare
  // `\title` (ukbill.cls:497 `\textbf{\title}`) is nothing, as the `\relax` it
  // used to be; memoir's `\title[<short>]{…}` skips the short form.
  // Reads its own lookahead rather than `\@ifnextchar`: a constructor digests
  // `\textbf{\title}`'s argument as an isolated list, whose end reads as nothing.
  DefMacro!("\\lx@deposit@field DefToken", sub[(field)] {
    let mut next = read_non_space()?;
    if next == Some(T_OTHER!("[")) {
      let mut depth = 0i32;
      while let Some(t) = read_token()? {
        match t.get_catcode() {
          Catcode::BEGIN => depth += 1,
          Catcode::END => depth -= 1,
          _ if depth == 0 && t == T_OTHER!("]") => break,
          _ => {},
        }
      }
      next = read_non_space()?;
    }
    match next {
      Some(t) if t.get_catcode() == Catcode::BEGIN => {
        unread_one(t);
        let value = read_balanced(ExpansionLevel::Off, false, true)?;
        let mut out = vec![T_CS!("\\gdef"), field, T_BEGIN!()];
        // A `#` in the value is text here, not a parameter of the `\gdef`.
        for t in value.unlist() {
          if t.get_catcode() == Catcode::PARAM {
            out.push(t);
          }
          out.push(t);
        }
        out.push(T_END!());
        out
      },
      Some(t) => {
        unread_one(t);
        vec![]
      },
      None => vec![],
    }
  });
  // `\let`, not `\def`: `\title` and friends are locked, and the lock ignores a
  // redefinition.
  RawTeX!(r"\def\lx@deposit@title{\lx@deposit@field\@title}\def\lx@deposit@author{\lx@deposit@field\@author}\def\lx@deposit@date{\lx@deposit@field\@date}\def\lx@deposit@setters{\let\title\lx@deposit@title\let\author\lx@deposit@author\let\date\lx@deposit@date}");
  // article.cls's `\maketitle` clears `\and` (`\global\let\and\relax`); amsart's keeps it
  // (amsart.cls:599-621: `\authors` holds `\and`-joined names), so a class can empty the hook.
  RawTeX!(r"\def\lx@maketitle@clear@and{\global\let\and\relax}");
  // What a class runs as its `\maketitle` begins (acmart.cls:2217-2220 `\AtBeginMaketitle`): bindings extend
  // `\lx@maketitle@begin`, ahead of the title block, as they extend `\lx@maketitle@body` behind it (acmart papers
  // set their copyright and conference there: 2203.08314, 2603.15453).
  DefMacro!("\\lx@maketitle@begin", "");
  DefMacro!(
    "\\lx@maketitle@body",
    r"\lx@maketitle@begin\lx@maketitle@supersede\lx@author@tail\lx@date@legend\lx@store@defaults\lx@frontmatterhere\let\lx@frontmatter@fallback\relax\lx@startsection@hook\lx@deposit@maketitle\lx@text@before@title\lx@maketitle@twocolumn\lx@store@untypeset\global\let\thanks\relax\global\let\@maketitle\relax\global\let\@thanks\@empty\global\let\@author\@empty\global\let\@date\@empty\global\let\@title\@empty\lx@maketitle@clear@and\global\let\lx@maketitle@opts\relax\lx@maketitle@cleanup",
    locked => true
  );
  // article.cls's `\maketitle` ends by disabling itself and the setters
  // (`\global\let\title\relax` …). A class that `\renewcommand`s `\maketitle`
  // WITHOUT that cleanup (schooldocs.sty:136 — it re-runs `\title`/
  // `\maketitle` per exam variant, :168-178 `\correct` chains `\@title`
  // through `\@originaltitle`) had its redefinition dropped by the lock, and
  // the kernel cleanup then made every later `\title` a no-op, so the second
  // `\correct` captured a self-referential `\@originaltitle` and
  // `\makesmalltitle` recursed without end (`PushbackLimit`; schooldocs-
  // examples; pdflatex clean). The locked binding stays the semantic source;
  // only the self-disabling half yields when the class took `\maketitle`
  // over (`\maketitle:redefined`, recorded at the locked drop, state.rs).
  // Guard: `perfect_kernel_batch54::maketitle_cleanup_yields_to_a_class_redefinition`.
  DefPrimitive!("\\lx@maketitle@cleanup", sub[_args] {
    // (this title page's readings, and the `\@author` prefix `\lx@author@tail` kept for them: `title_page_reading`)
    title_page_reading::end_title_page_epoch();
    // (the title marks the kernel read off this `\maketitle` end with it)
    end_title_marks_read();
    if !lookup_bool("\\maketitle:redefined") {
      for cs in ["\\maketitle", "\\title", "\\author", "\\date"] {
        let_i(&T_CS!(cs), &T_CS!("\\relax"), Some(Scope::Global));
      }
    }
    Ok(())
  });
  // In case \maketitle isn't used in the document, let's check for it.
  AddToMacro!("\\lx@startsection@hook", "\\lx@frontmatter@fallback");
  // in cases such as titlepage, the document end is the last fallback.
  let _ = push_value(
    "@at@end@document",
    Tokens!(T_CS!("\\lx@frontmatter@fallback")),
  );

  DefMacro!("\\@thanks", "\\@empty");
  // Perl (PR #2767): `\thanks[]{}` → '\def\@thanks{#2}\lx@add@pubnote{#2}' —
  // optional arg for OmniBus use (thrown away). #2 is the required body.
  //
  // SURPASS-PERL (Cluster A, docs/SYNC_STATUS.md L201-208): `[opt]` is
  // identifier-shape (a label tag, e.g. `\thanks[funding-1]{…}`). Switch
  // to `OptionalSemiverbatim` so a literal `_` in the label doesn't bleed
  // through as `T_SUB` and trip the script-handler text-mode error.
  // Perl uses default catcodes for `[opt]` and SHARES the failure mode.
  DefMacro!(
    "\\thanks OptionalSemiverbatim {}",
    r"\def\@thanks{#2}\lx@add@pubnote{#2}", robust => true);
  // ijmart.cls:180-182's `\thanks` accumulates `\thankses`, which its
  // `\@maketitle` (:246) lays out; ours emits a pubnote instead, so the
  // accumulator stays at its class-initial empty value for the layout run
  // under `\lx@deposit@maketitle` (OXIDIZED_DESIGN #124; ijmart doc).
  DefMacro!("\\thankses", "");

  // Abstract SHOULD have been so simple, but seems to be a magnet for abuse & confusion.
  // Standard LaTeX classes expect it after \maketitle, and deposit it where found.
  // But many others expect it declared before \maketitle & include it within!
  // Moreover, while it's generally defined as an environment,
  // some users get away with writing \abstract{text} or even \abstract text ... \section?

  // If called as environment, it SHOULD close as environment, as well.
  // LaTeX's abstract begins by ending the paragraph it interrupts — `\quotation`'s
  // `\list` (article.cls:377-387), `\titlepage`, `\section*` — so text after it is
  // a paragraph of its own (Perl kept it in the paragraph before, which the cover
  // then moved ahead of the abstract; 59f, OXIDIZED_DESIGN_DIVERGENCES #407).
  DefMacro!(T_CS!("\\begin{abstract}"), None, "\\par\\lx@abstract@begun\\lx@begin@abstract");
  // An abstract begun with `\begin`: its body's frame records the environment (`lx@until@begun`, read by
  // `begun_environment`; set by `\lx@abstract@class@setters`, frontmatter_stores.rs, its first token), whose end LaTeX
  // checks at `\end{document}` or owes after a heading closed it; the command forms do not.
  DefPrimitive!("\\lx@abstract@begun", {
    assign_value("lx_abstract_begun", true, Some(Scope::Global));
  });
  DefMacro!(T_CS!("\\end{abstract}"), None, "\\lx@end@abstract\\lx@abstract@end@seen");
  // If called directly, maybe as
  //   \abstract{text}
  // OR \abstract text \endabstract
  // OR even \abstract text... \somethingelse  (section? \par ?)
  DefMacro!("\\abstract", {
    if if_next(T_BEGIN!())? {
      // `\abstract{…}` is NOT a macro call in LaTeX: `\abstract` is the
      // environment's begin code and `{…}` a plain group the body is read
      // through incrementally, so a `\makeatletter` inside it takes effect
      // before the `\patch@level` that follows (char-list-alphabeta.tex:88-103,
      // char-list). Taking the group as a pre-tokenized `{}` argument
      // (`\lx@add@abstract{#1}`) split it into `\patch`+`@level` — Perl shares
      // that (PLANS P74). Keep the group a group: open the abstract, re-emit
      // the `{`, and let the group's end close the abstract via `\aftergroup`.
      // Guard: `perfect_kernel_batch54::braced_abstract_reads_its_body_incrementally`.
      //
      // UNLESS the class redefined `\abstract` as an argument-taking command
      // (ryethesis.cls:344 `\newcommand{\abstract}[1]{…\gdef\ryethesis@
      // theabstract{…#1}}`, apa7.cls:785 `\def\abstract#1{\gdef\@abstract{#1}}`
      // and ~25 TL classes, all store-then-use at `\maketitle`/`\frontmatter`):
      // then real TeX reads `{…}` as ONE pre-tokenized argument whose macros
      // expand later — `\abstract{\Gls{LI}…}` before `\newacronym{LI}`
      // (ryethesis ryesample) is valid. The lock keeps our frontmatter capture
      // but records the dropped signature (`\abstract:redefined@nargs`); route
      // to the deferred `\lx@add@abstract` (Perl latex_constructs.pool.ltxml:
      // 1136-1143) exactly when the class's own `\abstract` took an argument.
      // Guard: `perfect_kernel_batch56::class_redefined_abstract_defers_its_argument`.
      let class_nargs = match lookup_value("\\abstract:redefined@nargs") {
        Some(Stored::Number(n)) => n.value_of(),
        _ => 0,
      };
      if class_nargs >= 1 {
        let body = read_arg(ExpansionLevel::Off)?;
        // …after the class's own `\abstract` ran for its flags and stores (`replay_class_setter`, 64k)
        let mut toks = Tokens!(T_CS!("\\lx@replay@class@setter"), T_BEGIN!()).unlist();
        toks.extend(ExplodeText!("abstract"));
        toks.extend([T_END!(), T_BEGIN!(), T_END!(), T_BEGIN!()]);
        toks.extend(body.unlist_ref().iter().copied());
        toks.push(T_END!());
        toks.extend([T_CS!("\\lx@add@abstract"), T_BEGIN!()]);
        toks.extend(body.unlist_ref().iter().copied());
        toks.push(T_END!());
        return Ok(Tokens::new(toks));
      }
      read_token()?;
      // A `\section` inside an unbalanced `\abstract{` ends the abstract as
      // in the brace-less form: the section hook's `\lx@end@abstract` arrives
      // inside the `{` group (a NESTED digest body, `tex_box.rs`), where
      // `until_terminal_inside_group` (stomach.rs) closes the runaway group
      // and ends the body (screenplay-pkg.tex:67).
      // (Perl's `\lx@add@abstract`, which queues it: a later abstract's `\lx@clear@frontmatter` before the next flush
      // dequeues it, `command_form` — sn-jnl's template `\abstract{…}` and the paper's, 2305.00493)
      let mut toks = Tokens!(
        T_CS!("\\par"),
        T_CS!("\\g@addto@macro"), T_CS!("\\lx@startsection@hook"), T_CS!("\\maybe@end@abstract"),
        T_CS!("\\lx@begin@abstract"), T_OTHER!("[")).unlist();
      toks.extend(ExplodeText!("command_form=true"));
      toks.extend([
        T_OTHER!("]"),
        T_BEGIN!(),
        T_CS!("\\lx@abstract@own@group"),
        T_CS!("\\aftergroup"),
        T_CS!("\\lx@end@abstract"),
      ]);
      Tokens::new(toks)
    } else {
      // When \abstract is used without braces (e.g. \abstract ... \section{...}),
      // add \maybe@end@abstract to \lx@startsection@hook so the abstract closes
      // when the next sectioning command starts.
      // The brace-less form is the environment's bare begin code, which opens no TeX group
      // (article.cls:377-387: under `twocolumn` a `\section*`, else `\quotation`), so the `\endgroup` of
      // an enclosing group ends the abstract first, as for any bare `\X` (`\lx@abstract@bare@frame`).
      Tokens!(
        T_CS!("\\par"),
        T_CS!("\\g@addto@macro"), T_CS!("\\lx@startsection@hook"), T_CS!("\\maybe@end@abstract"),
        T_CS!("\\lx@abstract@braceless"), T_CS!("\\lx@begin@abstract"), T_CS!("\\lx@abstract@bare@frame"))
    }
  },
  locked => true);

  DefMacro!(
    "\\endabstract",
    "\\lx@end@abstract\\let\\maybe@end@abstract\\relax\\lx@abstract@end@seen"
  );
  // (the `\end{abstract}` a heading-ended `\begin{abstract}` owes, `\lx@heading@ends@frontmatter`)
  DefPrimitive!("\\lx@abstract@end@seen", {
    assign_value("lx_abstract_owes_end", false, Some(Scope::Global));
  });
  // A token at the head of a brace-less `\abstract`'s body, read in the frame `\lx@add@frontmatter@until` digests it in:
  // marks that frame as a bare environment's, ended by `\lx@end@abstract`, so the `\endgroup` of an enclosing group
  // meeting it ends the abstract and then its own group (stomach.rs `close_environment_frame`; an Info, as TeX
  // has no mismatch): `\twocolumn[\begin{@twocolumnfalse}\maketitle\abstract … \end{@twocolumnfalse}]`
  // (witness 2305.17823).
  // A heading at section level or above (`\@startsection`, sect04.rs) inside an abstract, not from a group in a
  // `\begin{abstract}` (`heading_in_abstract`), ends the abstract there (user
  // ruling 2026-10-18: "a \section inside an abstract should close/complete the abstract"; Perl errs `<ltx:section>
  // isn't allowed in <ltx:abstract>`, and ours kept it nested, schema-invalid): the abstract's terminal is read before
  // the heading, which starts the body with the text after it, as for the brace-less form's `\lx@startsection@hook`. Not
  // inside a replayed class code, whose `\section*{\abstractname}` is the class's own heading, discarded with the replay.
  // A `\begin{abstract}` so ended still owes its `\end{abstract}`: one missing at `\end{document}` is LaTeX's error
  // (sect02.rs `\lx@end@open@frontmatter`). Keywords end there alike: an environment's begin code called as a command
  // has no extent — mn2e.cls:993-1003 `\keywords` opens a `\list` no `\endkeywords` closes, spconf's `\keywords` is a
  // label — and the text the author gave it ends where the paper's first section begins; read as the open body, the
  // whole document went into `<ltx:keywords>` (mn2e `\keywords{…}` 1004.2791, mnras `\keywords: …` 2201.07008, spconf
  // `\keywords …` 2309.07195).
  DefPrimitive!("\\lx@heading@ends@frontmatter", {
    let terminal = lookup_token("lx@until@terminal");
    // (in a group or an environment that stays open around it, 1112.2254; a runaway `\abstract{…` still ends, 65c)
    let begun = lookup_value("lx@until@begun").is_some();
    let nested = heading_in_abstract::heading_stays_in_group(&heading_in_abstract::begun_body());
    if !lookup_bool("lx_replaying_class_setter")
      && !nested
      && let Some(terminal) = terminal.filter(|t| *t == T_CS!("\\lx@end@abstract") || *t == T_CS!("\\lx@end@keywords"))
    {
      if terminal == T_CS!("\\lx@end@abstract") && (begun || begun_environment().is_some()) {
        assign_value("lx_abstract_owes_end", true, Some(Scope::Global));
      }
      unread(Tokens!(terminal));
    }
  });
  // A starred heading that is the first content of a `\begin{abstract}` or an `\abstract{…}` is the abstract's own
  // (`\begin{abstract}\section*{Abstract} text`): it stays, with the text after it, in the abstract, as pdflatex
  // prints it (DG 2026-12-20, ABSSTARHEAD); any other heading ends it as above.
  DefPrimitive!("\\lx@starred@heading@ends@frontmatter", {
    let begun = begun_environment().as_deref() == Some("abstract");
    let first_in_abstract =
      (begun || heading_in_abstract::abstract_own_group()) && with_box_list(|list| list.iter().all(Digested::is_skippable));
    if first_in_abstract {
      if !begun {
        // (read by the section hook's `\maybe@end@abstract`, which `\abstract{…}` queued)
        assign_value("lx_heading_kept_in_abstract", true, Some(Scope::Global));
      }
    } else {
      unread(Tokens!(T_CS!("\\lx@heading@ends@frontmatter")));
    }
  });
  // The bibliography begins with a heading (article.cls:565-566 `\section*{\refname}`), which ends an abstract or
  // keywords opened as a command as a `\section` does (the TOC's alike, OD #753): `\begin{thebibliography}` before its
  // group (`begin_environment_by_macro`, mod.rs) and `\bibliography` (sect11.rs). A `\begin{abstract}` is left alone:
  // elsarticle's program summary holds its own bibliography (2503.17910). The abstract so ended keeps its first
  // paragraph (`\lx@add@frontmatter@until`, `lx_abstract_ended_late`): M1 hep-th0110297, 1108.5171, 1405.5825,
  // hep-th0602212; M2 math0006149, 1408.0340, 1501.04098, 1710.10154. OXIDIZED_DESIGN_DIVERGENCES #1101.
  DefPrimitive!("\\lx@bibliography@ends@frontmatter", {
    if !in_speculative_digestion()
      && !lookup_bool("lx_replaying_class_setter")
      && lookup_token("lx@until@terminal").is_some()
      && begun_environment().is_none()
    {
      // (read and cleared by the abstract this ends: `\lx@add@frontmatter@until`)
      assign_value("lx_abstract_ended_late", "bibliography", Some(Scope::Global));
      unread(Tokens!(T_CS!("\\lx@heading@ends@frontmatter"), T_CS!("\\lx@startsection@hook")));
    }
  });
  // Before a brace-less `\abstract`'s body: a class's refused begin code is not replayed for it
  // (`\lx@abstract@class@setters`, frontmatter_stores.rs). Without its end code it has no extent in TeX, and its
  // bindings would hold for the rest of the abstract: `\let\section\absection` (frontiersFPHY.cls:520) would disable
  // the `\lx@startsection@hook` that ends the abstract, and the whole document went into it.
  DefPrimitive!("\\lx@abstract@braceless", {
    assign_value("lx_abstract_braceless", true, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@abstract@bare@frame", {
    assign_frame_value("lx@env@bare@end", T_CS!("\\lx@end@abstract"));
    // The frame is `\lx@add@frontmatter@until`'s; diagnostics about it name the environment.
    assign_frame_value("groupInitiator", T_CS!("\\abstract"));
  });
  // Locked against the class and package files (`:locked@files`, state.rs `is_name_locked`) with the
  // kernel's `\abstract`, which is locked against everyone (Perl locks an environment's pair,
  // Package.pm:1993-1997; its own `\endabstract`, latex_constructs.pool.ltxml:1144, is not): a
  // package's `\def\abstract{…\begingroup…}` was refused while its `\def\endabstract{\par\endgroup…}`
  // (IMjournal.sty:81/83) was taken, ending the kernel's abstract by closing a group it never opened
  // (1702.00108, 2304.05575; ~40 of 56 sampled run-336 papers). The document's own `\endabstract` stays
  // its own: an author's `\beginabstract … \endabstract` pair (gr-qc9405068, gr-qc9406008) is not the
  // kernel's. Nor is a style's paired with its own `\beginabstract` (state.rs `files_lock_holds`): nanosymp.sty:25-31's
  // list, whose end the lock refused, left open over the whole paper (cond-mat0105361).
  AssignValue!("\\endabstract:locked@files" => true, Some(Scope::Global));
  // (Perl's macro `\lx@end@abstract`, gated as `\lx@heading@ends@frontmatter`: `\tableofcontents` in a `{center}` inside
  // `\abstract{…}` stays in the abstract, as in Perl, 1704.06807)
  DefPrimitive!("\\maybe@end@abstract", {
    let kept = lookup_bool("lx_heading_kept_in_abstract");
    if kept {
      assign_value("lx_heading_kept_in_abstract", false, Some(Scope::Global));
    }
    if !kept && !heading_in_abstract::hook_leaves_abstract_open() {
      unread(Tokens!(T_CS!("\\lx@end@abstract")));
    }
  });
  // The `{` of `\abstract{…}` (`\abstract`): the body's own group, a heading directly in it ends the abstract.
  DefPrimitive!("\\lx@abstract@own@group", {
    assign_frame_value("lx@abstract@own@group", Stored::Number(Number(boxing_depth() as i64)));
  });
  // Perl `\format@title@abstract{\abstractname}` (latex_constructs.pool.ltxml:1153); a class's field setter
  // `\abstractname` (`name_reads_arguments`, cimart.cls:185, 2606.20584) is not read: the kernel's name instead.
  // A closure (so `\meaning` differs from Perl's body): the test is on `\abstractname`'s parameters, no TeX conditional.
  DefMacro!("\\lx@abstract@name", sub[_args] {
    let mut tokens = vec![T_CS!("\\format@title@abstract"), T_BEGIN!()];
    if name_reads_arguments(&T_CS!("\\abstractname")) {
      tokens.extend(Explode!("Abstract"));
    } else {
      tokens.push(T_CS!("\\abstractname"));
    }
    tokens.push(T_END!());
    Ok(Tokens::new(tokens))
  }); // Redefine
  DefMacro!("\\abstractname", "Abstract");
  // Perl: `\format@title@abstract{}` -> `#1` (identity). SURPASS (html_feedback#6870,
  // OXIDIZED_DESIGN_DIVERGENCES #121): this hook is the designated place to format the
  // abstract heading, whose extracted `name=` is a plain-text label. When users write
  // `\renewcommand{\abstractname}{\centering {\large Abstract}}`, digesting the name
  // leaks `\centering`'s constructor reversion as literal text (`\centeringAbstract`);
  // Perl leaks it identically. Neutralize alignment declarations inside a group during
  // name extraction, mirroring the `titlepage` neutralization of `\centering` (below):
  // a no-op macro (`\@empty`), not `\relax`, so a `\begin{centering}` still finds it
  // defined (LaTeX's `\begin` takes a `\relax` meaning for an undefined environment).
  // Font-size/series primitives (`\large`, `\bfseries`) already produce no text leak.
  DefMacro!(
    "\\format@title@abstract{}",
    "{\\let\\centering\\@empty\\let\\raggedright\\@empty\\let\\raggedleft\\@empty#1}"
  );

  // Hmm, titlepage is likely to be hairy, low-level markup,
  // without even title, author, etc, specified as such!
  // Hmm, should this even redefine author, title, etc so that they
  // are simply output?
  // This is horrible hackery; What we really need, I think, is the
  // ability to bind some sort of "Do <this> when we create a text box"...
  // ON Second Thought...
  // For the time being, ignore titlepage!
  // Maybe we could do some of this if there is no title/author
  // otherwise defined? Ugh!

  //DefEnvironment('{titlepage}','');
  // Or perhaps it's better just to ignore the markers?
  //DefMacro('\titlepage','');
  //DefMacro('\endtitlepage','');

  // Or perhaps not....
  // There's a title and other stuff in here, but how could we guess?
  // Well, there's likely to be a sequence of <p><text font="xx" fontsize="yy">...</text></p>
  // Presumably the earlier, larger one is title, rest are authors/affiliations...
  // Particularly, if they start with a pseudo superscript or other "marker", they're probably
  // affil! For now, we just give an info message
  // Inside a `\maketitle` deposit (`\lx@deposit@maketitle`, class `\@maketitle` or
  // dropped `\maketitle` body) the title,
  // author and date are nulled — the frontmatter carries them — so a class body
  // that lays its fields out on `\begin{titlepage}` (edmaths.sty:166-181,
  // ryethesis, wkmgr) builds no `ltx:titlepage`: the page layout means nothing
  // there, and the XSLT drops the document's title block whenever a titlepage
  // exists (it takes the titlepage to carry the title; LaTeXML-structure-xhtml.xsl
  // `ltx:title`), which lost edmaths' title/author/date from the HTML. The fields
  // stay, in place. Guard `perfect_kernel_batch56::class_maketitle_titlepage_keeps_the_title_block`.
  DefEnvironment!("{titlepage}", sub[document, _args, props] {
      if let Some(Stored::Digested(body)) = props.get("body") {
        if props.contains_key("fields") {
          // (no element of its own; the one placement pass runs where the page ends, as for a built one)
          document.absorb(body, None)?;
          place_frontmatter(document, false, FrontmatterAnchor::LeadingFrontmatter)?;
          demote_stranded_titlepage(document)?;
        } else {
          construct_titlepage(document, body)?;
        }
      }
      Ok(())
    },
    properties => sub[_args] {
      let mut map = stored_map!();
      if lookup_bool("lx_depositing_frontmatter_fields") {
        map.insert("fields", Stored::String(pin("true")));
      }
      Ok(map)
    },
    before_digest => {
      // Perl latex_constructs.pool.ltxml:1168 lets `\centering` to `\relax`, which the
      // `\begin` of a `\begin{centering}` inside the titlepage then takes for an undefined
      // environment (Perl :193-207, LaTeX's `\@ifundefined`), an Error pdflatex never
      // raises: the real `{titlepage}` leaves `\centering` alone. A no-op macro keeps the
      // neutralization and the environment defined. Witnesses hep-th9703192,
      // cond-mat9607110, hep-lat0402021 (run 336, ~1,078 papers).
      Let!("\\centering", "\\@empty");
      // A cover the document lays out (not a `\maketitle` deposit's, which builds no `ltx:titlepage`): the kernel
      // `\title` and `\author` called in it also run the class's own refused printing ones (`titlepage_class_call`).
      if !lookup_bool("lx_depositing_frontmatter_fields") && !lookup_bool("lx_titlepage_cover") {
        assign_value("lx_titlepage_cover", true, Some(Scope::Local));
        route_cover_setters()?;
      }
      assign_value("frontmatter_deferred", true, Some(Scope::Global));
      AddToMacro!("\\lx@maketitle@body", "\\unwind@titlepage");
      // A two-column page's title page is set in one column, two again after it (article.cls:413, :420, book.cls:493,
      // :500, report.cls:488, :495 `\if@twocolumn \@restonecoltrue\onecolumn`): the line registers are the text width.
      if x_equals(&T_CS!("\\if@twocolumn"), &T_CS!("\\iftrue")) && !lookup_bool(TITLEPAGE_KEEPS_COLUMNS) {
        assign_value(TITLEPAGE_RESTORES_TWO_COLUMNS, true, Some(Scope::Global));
        digest(TokenizeInternal!(r"\global\@twocolumnfalse\lx@panel@page@onecolumn"))?;
      }
      // In titlepage, abstract is simpler: direct body. The
      // surrounding titlepage is internal_vertical, but if we leave
      // this redefinition without an explicit mode, paragraph entry
      // inside the abstract body pushes a horizontal frame, after
      // which BOUND_MODE no longer ends with "vertical" — and the
      // `$$math$$` display-math check in `TeX_Math.pool.ltxml:65`
      // (Rust mirror at tex_math.rs:447) silently fails to recognize
      // the second `$`, cascading to `_/^` "can only appear in math
      // mode" errors. Driver: hep-th0009013 (abstract inside
      // titlepage with `$$math$$` after preceding paragraph text).
      // The standard `\abstract` env at L4408 already sets
      // `mode => "internal_vertical"` for the same reason. Match it.
      DefEnvironment!("{abstract}", "<ltx:abstract>#body</ltx:abstract>",
        mode => "internal_vertical");
      // Perl (PR #2767): Titlepage env should redefine \abstract correctly.
      DefConstructor!("\\abstract{}", "<ltx:abstract>#1</ltx:abstract>");
    },
    before_digest_end => {
      if lookup_bool(TITLEPAGE_RESTORES_TWO_COLUMNS) {
        assign_value(TITLEPAGE_RESTORES_TWO_COLUMNS, false, Some(Scope::Global));
        digest(TokenizeInternal!(r"\global\@twocolumntrue\lx@panel@page@twocolumn"))?;
      }
      digest(Tokens!(T_CS!("\\maybe@end@titlepage")))?
    },
    // NOT locked: report/book define `{titlepage}` with `\newenvironment`, so
    // a class may legitimately `\def\titlepage{…}` as a plain vertical macro
    // (uwthesis.cls:610, used as `{… \titlepage }` at uwthesis.tex:95-102).
    // Perl latex_constructs.pool:1183 locks it, so the class `\def` was
    // refused and the bare `\titlepage` opened the internal_vertical
    // environment frame that the `}` then met ("Attempt to close a group
    // that switched to mode internal_vertical"; KPE #172). A document that
    // does not redefine it still gets this binding. Guard:
    // `perfect_kernel_batch54::titlepage_environment_is_overridable`.
    mode => "internal_vertical"
  );

  Let!("\\lx@kernel@titlepage", "\\titlepage");
  Tag!("ltx:titlepage", auto_close => true);

  // `\maybe@end@title` is a Rust-only addition (not in Perl); defined in
  // `latex_constructs_rust_only.rs` (which loads last, after this file).

  DefConstructor!("\\maybe@end@titlepage", sub[document,_args,_props] {
    document.maybe_close_element("ltx:titlepage")?;
  });
  // Perl latex_constructs.pool.ltxml:1187-1193 unwraps the titlepage in place
  // (`unwrapNodes` = `replaceNode`, no model check). When the class's own
  // `\maketitle` opened a titlepage inside the document's `{titlepage}`
  // (jlreq.cls:5501-5527 under `\begin{titlepage}\maketitle\end{titlepage}`:
  // gckanbun-doc, kksymbols-doc), the unwound children land where their
  // parent cannot hold them — an empty `<p>` straight under `<document>`,
  // schema-invalid. Each such child is wrapped in the element the model
  // auto-opens for it there (`<p>` → `<para>`), the shape ordinary paragraph
  // flow gives it; admissible children stay as they are. OXIDIZED_DESIGN #263.
  // Guards `perfect_kernel_batch56::unwound_titlepage_rehomes_a_printed_paragraph` (a class `\@maketitle`'s printed
  // paragraph, deposited in the document's `{titlepage}`) and `…::unwound_titlepage_rehomes_its_paragraphs` (jlreq).
  DefConstructor!("\\unwind@titlepage", sub[document,_args,_props] {
    if let Some(titlepage) = document.maybe_close_element("ltx:titlepage")? {
      // The unwound cover no longer stands in for the document's `<ltx:title>`, which the HTML then displays: the
      // class's own printing `\title` run on it goes (OXIDIZED_DESIGN #629; review probe p13).
      drop_cover_title_ink(document, &titlepage)?;
      let parent = titlepage.get_parent();
      let children: Vec<Node> = titlepage
        .get_child_nodes()
        .into_iter()
        .filter(|c| c.get_type() == Some(NodeType::ElementNode))
        .collect();
      document.unwrap_nodes(titlepage)?;
      if let Some(parent) = parent {
        let pq = document::get_node_qname(&parent);
        for child in children {
          let cq = document::get_node_qname(&child);
          if !document::can_contain_qsym(pq, cq)
            && let Some(inter) = document::can_contain_indirect(pq, cq)
          {
            let inter = to_string(inter);
            document.wrap_nodes(&inter, vec![child])?;
          }
        }
      }
    }
  });

  def_macro_noop("\\sectionmark{}")?;
  def_macro_noop("\\subsectionmark{}")?;
  def_macro_noop("\\subsubsectionmark{}")?;
  def_macro_noop("\\paragraphmark{}")?;
  def_macro_noop("\\subparagraphmark{}")?;
  def_macro_noop("\\@oddfoot")?;
  def_macro_noop("\\@oddhed")?;
  def_macro_noop("\\@evenfoot")?;
  def_macro_noop("\\@evenfoot")?;

  Ok(())
}

/// `text` without one lone balanced brace group around it — the strip TeX makes of a delimited argument that is a
/// single group (tex.web §400, tex.web:8159-8167): `{makecell}` → `makecell`, `{a}{b}` and `a{b}` unchanged.
pub(crate) fn strip_lone_group(text: &str) -> &str {
  let Some(inner) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
    return text;
  };
  let mut depth = 0usize;
  for c in inner.chars() {
    match c {
      '{' => depth += 1,
      '}' if depth == 0 => return text,
      '}' => depth -= 1,
      _ => {},
    }
  }
  if depth == 0 { inner } else { text }
}

/// Does `text` hold whitespace outside every brace group?
fn has_outer_whitespace(text: &str) -> bool {
  let mut depth = 0usize;
  for c in text.chars() {
    match c {
      '{' => depth += 1,
      '}' => depth = depth.saturating_sub(1),
      c if depth == 0 && c.is_whitespace() => return true,
      _ => {},
    }
  }
  false
}

/// The file names a `\usepackage`/`\RequirePackage` list requests, as latex.ltx reads them. Four delimited
/// arguments each lose a lone brace group (§400, [`strip_lone_group`]): the list as `\@fileswith@pti@ns`'s
/// `[`-delimited #3 (latex.ltx:18714) and as `\zap@space`'s space-delimited #1 (:18695, applied at :18735), then each
/// item as `\reserved@b`'s `,`-delimited ##1 (:18727-18734) and as `\@onefilewithoptions`'s `[`-delimited #1 (:18740)
/// — so `\usepackage{{{{{x}}}}}` loads `x`. `\zap@space` drops the spaces, Perl every whitespace
/// (latex_constructs.pool.ltxml:799 `$pkg =~ s/\s+//g`), and an empty or a `%` item is skipped as Perl skips it
/// (2605.12897, 2606.09700 `\usepackage{{makecell}}`). Limit: `\zap@space`'s strip is taken for a list without
/// whitespace outside its groups; with such whitespace (`{{x}} ,y`) TeX's chunk-by-chunk strip is not followed, and
/// each item loses two groups. No file name has braces, so no name is stripped that TeX keeps.
fn requested_package_names(list: &str) -> Vec<String> {
  let list = strip_lone_group(list.trim());
  let list = if has_outer_whitespace(list) {
    list
  } else {
    strip_lone_group(list)
  };
  OPTS_REGEX
    .split(list)
    .map(|item| {
      let item: String = item.chars().filter(|c| !c.is_whitespace()).collect();
      strip_lone_group(strip_lone_group(&item)).to_string()
    })
    .filter(|s| !s.is_empty() && !s.starts_with('%'))
    .collect()
}

/// A class name as latex.ltx reads it: the `[`-delimited argument of `\@fileswith@pti@ns` (latex.ltx:18714), then
/// that of `\@onefilewithoptions` (:18740), each losing a lone brace group (§400); whitespace goes as Perl strips it
/// (latex_constructs.pool.ltxml:821, LaTeX.pool.ltxml:57).
pub(crate) fn requested_class_name(text: &str) -> String {
  let name: String = text.chars().filter(|c| !c.is_whitespace()).collect();
  strip_lone_group(strip_lone_group(&name)).to_string()
}

/// Respell a load's file-name argument `n` (what the `<?latexml package=…?>`/`class=…` PI shows) as Perl's PI spells
/// it, when it holds braces: Perl's `#2` is the digested argument, whose groups leave no braces, so its PI shows the
/// text without them and with its whitespace (`\usepackage{{amsmath}, { amssymb }}` → `amsmath,  amssymb `,
/// `{{makecell}}` → `makecell`).
pub(crate) fn respell_file_argument(whatsit: &mut Whatsit, n: usize) -> Result<()> {
  let Some(arg) = whatsit.get_arg_mut(n) else {
    return Ok(());
  };
  let text = arg.to_string();
  if text.contains(['{', '}']) {
    let spelling: String = text.chars().filter(|c| !matches!(c, '{' | '}')).collect();
    *arg = digest(Tokens::new(Explode!(&spelling)))?;
  }
  Ok(())
}

/// latex.ltx:18514 `\@pass@ptions`: an option list is stored by
/// `\protected@xdef` — expanded once with `\protect` = `\@unexpandable@protect`,
/// e-TeX `\protected` macros left standing. Full expansion (`Expand!`) ran
/// their bodies: under the byte mouth a CJK byte in `[piecechar={C}{炮}]`
/// expands through ctex's protected `\CTEX@char@nnn` (ctex-engine-pdftex.def:
/// 294-317) to `\CJK@ignorespaces` = CJKspace.sty:46 `\futurelet\CJK@next@token
/// …`, whose lookahead name was force-expanded and stubbed (chinesechess,
/// sweep 70: `undefined \CJK@next@token` + a runaway text node). Guard:
/// `perfect_kernel_batch56::package_options_are_stored_by_protected_xdef`.
pub(crate) fn protected_xdef_options<T: Into<Tokens>>(tokens: T) -> Result<Tokens> {
  with_unexpandable_protect(|| do_expand_partially(tokens))
}

/// latex.ltx:18523 `\expandafter{#2}`: the raw option record holds the
/// argument tokens with only the first expanded once (`\PassOptionsToClass
/// {\CurrentOption}{…}` records the option's name), computed as the kernel
/// would, by `\edef\lx@raw@opt@arg{\unexpanded\expandafter{…}}` (a local
/// scratch macro).
fn raw_option_argument(tokens: Tokens) -> Result<Tokens> {
  let scratch = T_CS!("\\lx@raw@opt@arg");
  let mut edef = vec![
    T_CS!("\\edef"),
    scratch,
    T_BEGIN!(),
    T_CS!("\\unexpanded"),
    T_CS!("\\expandafter"),
    T_BEGIN!(),
  ];
  edef.extend(tokens.unlist());
  edef.push(T_END!());
  edef.push(T_END!());
  digest(Tokens::new(edef))?;
  Ok(match lookup_meaning(&scratch) {
    Some(Stored::Expandable(defn)) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.clone(),
      _ => Tokens::default(),
    },
    _ => Tokens::default(),
  })
}

/// The `<?latexml … options=?>` PI spelling of an option list: what digesting
/// it used to print (Perl's box: the tokens with their braces gone —
/// `pdftitle={Test}` reads `pdftitle=Test`, hypertest golden); the list itself
/// is never digested (`PackageOptions`).
pub(crate) fn options_pi_spelling(arg: Option<&Digested>) -> SymHashMap<Stored> {
  let mut map = stored_map!();
  if let Some(text) = arg.map(|a| a.to_string().replace(['{', '}'], ""))
    && !text.is_empty()
  {
    map.insert("options", Stored::String(pin(text)));
  }
  map
}

/// Whether every control sequence a dropped class body would run is defined
/// here (the `\lx@deposit@maketitle` replay gate). The arguments of a no-op
/// macro (a macro with parameters and an empty expansion, as `def_macro_noop`
/// builds) are discarded unread, so their tokens are skipped: eso-pic's
/// `\AddToShipoutPicture*{…}` holds a class's tikz title-page drawing that
/// never runs here, and its `\clip`/`\node`/`\foreach` rejected the whole
/// body with the flow content beside it (uantwerpendocs exam `\@extrainfo`,
/// phdthesis jury and contact blocks; batch 56ha, OXIDIZED_DESIGN #265). Since 59p:
/// - the dead branch of a `\newif` switch (a token meaning `\iftrue`/`\iffalse`) is not checked — the class
///   never runs it (uantwerpencoursetext's `\if@copyright\backgroundsetup{…}\fi`, uantwerpencoursetext.cls:474-477:
///   `\backgroundsetup` exists only under the `copyright` option, and the rejection lost its CONFIDENTIAL notice;
///   `live_branches`);
/// - a `\begin{E}…\end{E}` of an environment that installs its own commands is one unit (uantwerpenletter's
///   `\path`, defined only inside a `tikzpicture`, uantwerpenletter.cls:285-292; `defined_environment_span`);
/// - the arguments of a definition marked `replay_gate_skips_arguments:<cs>` are not checked: they are digested
///   under their own diagnostics hold (eso-pic's one-shot overlay);
/// - a rejection logs an `Info` naming the first undefined control sequence and the replay `what` it stops;
/// - since 64k, a `\let`'s source is not checked: TeX lets a control sequence to an undefined one silently
///   (JINST.cls:823 `\let\abstract\gobble`, with no `\gobble` in the class);
/// - since 61o, a control sequence the body itself defines before using it counts as defined: uiucthesis.cls:134-137
///   `\newcommand{\thesis@small}{\small}` then `{\thesis@small …}`, :147 `\newdimen\thesis@dim` (its title page,
///   degree statement and Urbana-Champaign line were lost; thesis-ex 86.1 %);
/// - since 75a the body is read as TeX runs it (OXIDIZED_DESIGN_DIVERGENCES #756): a `\def`/`\gdef`'s parameter text
///   and replacement text, and a `\newcommand`-family definition's default and body, are stored, not run (tex.web
///   §473), so they are checked where the body calls the macro ([`BodyDefinee`]) — sig-alternate-05-2015.cls:726-730's
///   `\def\@makefnmark{…\@thefnmark}` (1505.04771; 204 of the 3,000 sample papers) — while an `\edef`/`\xdef`'s is
///   checked in place; a called macro's parameter-text delimiters are matched, not run ([`delimiter_positions`];
///   nowfnt.cls:552 `\@nil`, 1912.00312); what a called macro defines and is undefined here is defined after the call
///   ([`callee_definees`]); `\futurelet` defines;
/// - the gate never reports a diagnostic: a parameter text is read by [`gate_parameters`], never by the definition
///   parser, whose ParamSpec Fatal is sticky; a `\csname`-made name's tokens are run in place and an `\expandafter`
///   chain's `{`-adjacent token is expanded in place, the rest of either's replacement text stored
///   ([`expandafter_definee`]; 75a review r3); a body whose definitions nest past [`GATE_DEFINITION_DEPTH`] is refused
///   with an Info;
/// - since 86d, a token TeX compares or shows but never runs is not checked ([`unrun_operands`],
///   OXIDIZED_DESIGN_DIVERGENCES #906): `\ifx`'s comparands, `\ifdefined`'s, `\string`'s, `\meaning`'s
///   (zaa.cls:166 `\ifx\@dedication\undefined`, 1902.07328), and a `\newif` switch there is no conditional
///   ([`switch_is_operand`]).
fn body_vocabulary_is_defined(body: &[Token], what: &str) -> bool {
  let mut definees: Vec<BodyDefinee> = Vec::new();
  vocabulary_is_defined(body, what, &mut definees, 0)
}

/// A control sequence the checked body defines itself: its replacement text and parameters when the body made it with
/// a definer that stores its replacement text unexpanded (`\def`, `\gdef`, `\newcommand`…; tex.web §473 `scan_toks`
/// with `xpand` false), checked where the body calls it, once.
struct BodyDefinee {
  cs:          Token,
  replacement: Option<Vec<Token>>,
  params:      Option<Vec<GateParam>>,
  checked:     bool,
}

/// A parameter of a macro the checked body calls, as far as [`delimiter_positions`] matches its call: the literal text
/// a parameter text opens with (`Match`), a parameter delimited by the text after it (`Until`), an undelimited one
/// (`Plain`), and any other kind (`Other`: a `#{` brace-delimited one, a binding's own parameter types), where matching
/// stops.
#[derive(Clone)]
enum GateParam {
  Match(Vec<Token>),
  Until(Vec<Token>),
  Plain,
  Other,
}

impl GateParam {
  /// The parameters of a macro defined here, as the gate matches them.
  fn of(params: &Parameters) -> Vec<GateParam> {
    params
      .get_parameters()
      .iter()
      .map(|p| {
        let text = || p.extra.first().map(|e| e.unlist_ref().to_vec());
        if p.name == pin!("Match") {
          text().map_or(GateParam::Other, GateParam::Match)
        } else if p.name == pin!("Until") {
          text().map_or(GateParam::Other, GateParam::Until)
        } else if p.name == pin!("Plain") {
          GateParam::Plain
        } else {
          GateParam::Other
        }
      })
      .collect()
  }
}

/// [`body_vocabulary_is_defined`] over `body`, with the definitions an enclosing body made (`definees`); `depth` bounds
/// the checks of the replacement texts a body calls.
fn vocabulary_is_defined(
  body: &[Token],
  what: &str,
  definees: &mut Vec<BodyDefinee>,
  depth: usize,
) -> bool {
  let body = live_branches(body);
  let body = &body[..];
  // the positions of the delimiters a called macro's parameter text matches (`\nowfnt@splitauthor#2,!,!,\@nil`)
  let mut delimiters: rustc_hash::FxHashSet<usize> = rustc_hash::FxHashSet::default();
  // the positions of the tokens a primitive compares or shows but never runs ([`unrun_operands`])
  let mut unrun: rustc_hash::FxHashSet<usize> = rustc_hash::FxHashSet::default();
  let mut i = 0;
  while i < body.len() {
    let t = &body[i];
    i += 1;
    if !matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE)
      || delimiters.contains(&(i - 1))
      || unrun.contains(&(i - 1))
    {
      continue;
    }
    unrun.extend(unrun_operands(body, i - 1));
    if *t == T_CS!("\\begin")
      && let Some(past) = defined_environment_span(body, i)
    {
      i = past;
      continue;
    }
    if t.with_str(|s| BODY_DEFINERS.contains(&s))
      && let Some(at) = body[i..].iter().position(|n| {
        !matches!(
          n.get_catcode(),
          Catcode::BEGIN | Catcode::SPACE | Catcode::OTHER
        )
      })
      && matches!(body[i + at].get_catcode(), Catcode::CS | Catcode::ACTIVE)
    {
      let at = i + at;
      let definee = body[at];
      if *t == T_CS!("\\let") {
        definees.push(BodyDefinee {
          cs:          definee,
          replacement: None,
          params:      None,
          checked:     true,
        });
        // past the definee, spaces, an optional `=` and one space, and the source (tex.web §1221)
        let is_space = |n: &Token| n.get_catcode() == Catcode::SPACE;
        let mut j = at + 1;
        while body.get(j).is_some_and(is_space) {
          j += 1;
        }
        if body.get(j).is_some_and(|n| *n == T_OTHER!("=")) {
          j += 1;
          if body.get(j).is_some_and(is_space) {
            j += 1;
          }
        }
        i = j + 1;
        continue;
      }
      // `\expandafter\def\expandafter\x\expandafter{\y…}` and `\expandafter\def\csname…\endcsname{…}`: the first token
      // of the replacement text is expanded once, or the name made, as the definition runs (tex.web §367-368, §372);
      // the rest of the replacement text is stored like any `\def`'s (§473), so only an `\edef`/`\xdef` reads it in
      // place. A chain this does not read this way is read in place.
      if definee == T_CS!("\\expandafter") || definee == T_CS!("\\csname") {
        let expanding = t.with_str(|s| s == "\\edef" || s == "\\xdef");
        if let Some(real) = expandafter_definee(body, at) {
          // `\x`, then nothing but `\expandafter`s up to the replacement text's brace
          let stored = stored_definition(body, t, real).filter(|s| {
            body[real + 1..s.open]
              .iter()
              .all(|u| *u == T_CS!("\\expandafter") || u.get_catcode() == Catcode::SPACE)
          });
          match stored {
            Some(StoredDefinition { replacement, past, open, .. }) if !expanding => {
              definees.push(BodyDefinee {
                cs:          body[real],
                replacement: Some(replacement),
                params:      Some(Vec::new()),
                checked:     false,
              });
              // the one token an `\expandafter` before the brace expands now
              if body[open - 1] == T_CS!("\\expandafter")
                && open + 1 < past - 1
                && !vocabulary_is_defined(&body[open + 1..open + 2], what, definees, depth)
              {
                return false;
              }
              i = past;
            },
            _ => {
              definees.push(BodyDefinee {
                cs:          body[real],
                replacement: None,
                params:      None,
                checked:     true,
              });
              i = real + 1;
            },
          }
          continue;
        }
        // `\csname`, perhaps after an `\expandafter` chain: its name tokens are run here; the definition then reads on
        // from `\endcsname` (the name it makes is not one the body can be checked calling)
        let mut k = at;
        while body
          .get(k)
          .is_some_and(|u| *u == T_CS!("\\expandafter") || u.get_catcode() == Catcode::SPACE)
        {
          k += 1;
        }
        let end = (body.get(k) == Some(&T_CS!("\\csname")))
          .then(|| {
            let mut level = 0usize;
            (k..body.len()).find(|&e| {
              if body[e] == T_CS!("\\csname") {
                level += 1;
              } else if body[e] == T_CS!("\\endcsname") {
                level -= 1;
              }
              level == 0
            })
          })
          .flatten();
        if let Some(end) = end
          && !expanding
          && let Some(StoredDefinition { past, .. }) = stored_definition(body, t, end)
        {
          if !vocabulary_is_defined(&body[k + 1..end], what, definees, depth) {
            return false;
          }
          i = past;
        }
        continue;
      }
      // `\def\cs<parameter text>{<replacement text>}`: the parameter text is never run, and only `\edef`/`\xdef`
      // expand the replacement text as they define (tex.web §473, §1218); the others store it, to run where the
      // body calls `\cs` (article.cls:206's `\def\@makefnmark{…\@thefnmark}`, copied into sig-alternate-05-2015.cls:
      // 726-730's `\maketitle` and run only by its footnotes, where latex.ltx defines `\@thefnmark`: 1505.04771).
      // `\newcommand{\cs}[n][default]{…}` stores the default and the body alike.
      if let Some(StoredDefinition {
        replacement,
        params,
        past,
        open,
      }) = stored_definition(body, t, at)
      {
        let unexpanded = !t.with_str(|s| s == "\\edef" || s == "\\xdef");
        definees.push(BodyDefinee {
          cs: definee,
          replacement: unexpanded.then_some(replacement),
          params,
          checked: !unexpanded,
        });
        // an `\edef`'s replacement text is expanded as it is defined: checked here, past the parameter text
        i = if t.with_str(|s| s == "\\edef" || s == "\\xdef") {
          open
        } else {
          past
        };
        continue;
      }
      for cs in std::iter::once(definee).chain(newif_switches(t, &definee)) {
        definees.push(BodyDefinee {
          cs,
          replacement: None,
          params: None,
          checked: true,
        });
      }
    }
    if let Some(k) = definees.iter().rposition(|d| d.cs == *t) {
      if let Some(params) = definees[k].params.clone() {
        delimiters.extend(delimiter_positions(body, i, &params));
      }
      if !definees[k].checked {
        definees[k].checked = true;
        if let Some(replacement) = definees[k].replacement.clone() {
          // a body whose own definitions call one another past the bound is not read to the end: refused, not admitted
          // unread
          if depth >= GATE_DEFINITION_DEPTH {
            Info!(
              "ignore",
              what,
              s!(
                "The {what} body was not replayed: its definitions call one another more than {GATE_DEFINITION_DEPTH} deep"
              )
            );
            return false;
          }
          if !vocabulary_is_defined(&replacement, what, definees, depth + 1) {
            return false;
          }
        }
      }
      continue;
    }
    let Some(meaning) = lookup_meaning(t) else {
      Info!(
        "ignore",
        what,
        s!(
          "The {what} body was not replayed: it uses {}, which is undefined here",
          t.to_string()
        )
      );
      return false;
    };
    if let Stored::Expandable(ref d) = meaning {
      if let Some(params) = d.get_parameters() {
        delimiters.extend(delimiter_positions(body, i, &GateParam::of(params)));
      }
      // What a macro the body calls defines is defined after the call: nowfnt.cls:552-575's `\nowfnt@splitauthor`
      // `\def`s the `\nowfnt@lastname` its `\author` (:581-600) then reads (1912.00312). Only a control sequence
      // undefined here, so a real meaning is never shadowed ([`callee_definees`]).
      if let Some(ExpansionBody::Tokens(callee)) = d.get_expansion() {
        for n in callee_definees(callee.unlist_ref()) {
          if !definees.iter().any(|d| d.cs == n) {
            definees.push(BodyDefinee {
              cs:          n,
              replacement: None,
              params:      None,
              checked:     true,
            });
          }
        }
      }
    }
    let own_hold = lookup_bool(&s!("replay_gate_skips_arguments:{}", t.to_string()));
    // An empty expansion is stored as `None`.
    let params = match meaning {
      Stored::Expandable(ref d)
        if own_hold
          || d
            .get_expansion()
            .is_none_or(|e| matches!(e, ExpansionBody::Tokens(x) if x.unlist_ref().is_empty())) =>
      {
        d.get_parameters().cloned()
      },
      Stored::Primitive(ref d) if own_hold => d.get_parameters().cloned(),
      _ => None,
    };
    if let Some(params) = params {
      for p in params.get_parameters() {
        i = skip_no_op_argument(body, i, p);
      }
    }
  }
  true
}

/// The positions of the tokens after `body[at]` that TeX compares or shows but never runs, when `body[at]` is a
/// primitive that reads them unexpanded: `\ifx`'s two comparands (tex.web §507, `get_next`), e-TeX's `\ifdefined`'s
/// one (etex.ch `if_def_code`), and `\string`'s and `\meaning`'s (§470-471, `get_token`). An undefined control
/// sequence there is none TeX meets: zaa.cls:166's `\ifx\@dedication\undefined` (1902.07328) and cms-tdr.cls:786's
/// `\ifx\cmsMessage\undefined` (2307.11186, 2507.13469) refused their `\maketitle` bodies, and the addresses they
/// print were lost. A parameter (`#1`) is one comparand. After `\expandafter\ifx`, a `\csname…\endcsname` first
/// comparand is made as the condition runs (its name tokens run, checked as any others) and the token after its
/// `\endcsname` is the second; any other token there is expanded once (§367) and nothing is skipped. `\noexpand`'s
/// operand is checked: in an `\edef`/`\xdef` replacement text (its main use) it is stored and runs later.
fn unrun_operands(body: &[Token], at: usize) -> Vec<usize> {
  let t = &body[at];
  let count = if *t == T_CS!("\\ifx") {
    2
  } else if [T_CS!("\\ifdefined"), T_CS!("\\string"), T_CS!("\\meaning")].contains(t) {
    1
  } else {
    return Vec::new();
  };
  // the positions one operand from `k` takes: a parameter's `#`s and the token after them, or one token
  let operand = |k: usize| -> std::ops::Range<usize> {
    let mut end = k;
    while body
      .get(end)
      .is_some_and(|u| u.get_catcode() == Catcode::PARAM)
    {
      end += 1;
    }
    k..(end + 1).min(body.len())
  };
  let mut k = at + 1;
  if count == 2 && at > 0 && body[at - 1] == T_CS!("\\expandafter") {
    if body.get(k) != Some(&T_CS!("\\csname")) {
      return Vec::new();
    }
    let mut level = 0usize;
    let Some(end) = (k..body.len()).find(|&e| {
      if body[e] == T_CS!("\\csname") {
        level += 1;
      } else if body[e] == T_CS!("\\endcsname") {
        level -= 1;
      }
      level == 0
    }) else {
      return Vec::new();
    };
    return operand(end + 1).collect();
  }
  let mut out = Vec::new();
  for _ in 0..count {
    let range = operand(k);
    k = range.end;
    out.extend(range);
  }
  out
}

/// A definition a checked body makes ([`stored_definition`]).
struct StoredDefinition {
  /// the replacement text it stores (a `\newcommand`'s default with it)
  replacement: Vec<Token>,
  /// the parameters a `\def`'s parameter text declares ([`gate_parameters`])
  params:      Option<Vec<GateParam>>,
  /// the index past the definition
  past:        usize,
  /// the index of the replacement text's opening brace
  open:        usize,
}

/// After a definer `t` whose definee is `body[at]`: the replacement text a `\def`-family or `\newcommand`-family
/// definer stores (a `\newcommand`'s default of its optional argument with it), the parameters a `\def`'s parameter
/// text declares, and the indices past the definition and of its replacement text's opening brace. `None` for any
/// other definer, or a definition this cannot read (no braced replacement text).
fn stored_definition(body: &[Token], t: &Token, at: usize) -> Option<StoredDefinition> {
  // (a name made, or a replacement text expanded, as the definition runs is read in place by the caller)
  if body[at] == T_CS!("\\csname") || body[at] == T_CS!("\\expandafter") {
    return None;
  }
  let group_past = |open: usize| -> Option<usize> {
    let mut level = 0usize;
    for (k, u) in body.iter().enumerate().skip(open) {
      match u.get_catcode() {
        Catcode::BEGIN => level += 1,
        Catcode::END => {
          level = level.checked_sub(1)?;
          if level == 0 {
            return Some(k + 1);
          }
        },
        _ => {},
      }
    }
    None
  };
  let name = t.to_string();
  if ["\\def", "\\gdef", "\\edef", "\\xdef"].contains(&name.as_str()) {
    // the parameter text runs up to the first `{` (tex.web §473-476)
    let open = (at + 1..body.len()).find(|&k| body[k].get_catcode() == Catcode::BEGIN)?;
    let past = group_past(open)?;
    let params = gate_parameters(&body[at + 1..open]);
    return Some(StoredDefinition {
      replacement: body[open + 1..past - 1].to_vec(),
      params,
      past,
      open,
    });
  }
  if ![
    "\\newcommand",
    "\\renewcommand",
    "\\providecommand",
    "\\DeclareRobustCommand",
  ]
  .contains(&name.as_str())
  {
    return None;
  }
  let skip_spaces = |mut k: usize| {
    while body
      .get(k)
      .is_some_and(|u| u.get_catcode() == Catcode::SPACE)
    {
      k += 1;
    }
    k
  };
  // past `\cs` or `{\cs}`
  let mut k = skip_spaces(at + 1);
  if body.get(k).is_some_and(|u| u.get_catcode() == Catcode::END) {
    k = skip_spaces(k + 1);
  }
  let mut replacement = Vec::new();
  // `[n]`, then `[default]`
  for n in 0..2 {
    if body.get(k) != Some(&T_OTHER!("[")) {
      break;
    }
    let close = (k + 1..body.len()).find(|&j| body[j] == T_OTHER!("]"))?;
    if n == 1 {
      replacement.extend_from_slice(&body[k + 1..close]);
    }
    k = skip_spaces(close + 1);
  }
  if !body
    .get(k)
    .is_some_and(|u| u.get_catcode() == Catcode::BEGIN)
  {
    return None;
  }
  let past = group_past(k)?;
  replacement.extend_from_slice(&body[k + 1..past - 1]);
  Some(StoredDefinition {
    replacement,
    params: None,
    past,
    open: k,
  })
}

/// The positions in `body` from `i` on of the delimiters a call of a macro with `params` matches: a `Match`
/// parameter's literal tokens and an `Until` parameter's delimiter, found as TeX finds them (tex.web §392-399: a
/// delimited argument runs to the first occurrence of its delimiter outside braces). TeX never runs these tokens —
/// the macro's parameter text consumes them (nowfnt.cls:552's `\nowfnt@splitauthor#1,#2,#3,#4\@nil`, called as
/// `\nowfnt@splitauthor#2,!,!,\@nil` by its `\author`: 1912.00312). The arguments themselves are checked as before.
/// Matching stops at the first parameter of another kind, or at one that does not match.
fn delimiter_positions(body: &[Token], i: usize, params: &[GateParam]) -> Vec<usize> {
  let mut out = Vec::new();
  if !params
    .iter()
    .any(|p| matches!(p, GateParam::Until(_) | GateParam::Match(_)))
  {
    return out;
  }
  let mut k = i;
  for p in params {
    if let GateParam::Match(lit) = p {
      if lit.is_empty() || !body[k.min(body.len())..].starts_with(lit) {
        break;
      }
      out.extend(k..k + lit.len());
      k += lit.len();
    } else if let GateParam::Until(delim) = p {
      let mut level = 0usize;
      let mut found = None;
      for j in k..body.len() {
        if level == 0 && !delim.is_empty() && body[j..].starts_with(delim) {
          found = Some(j);
          break;
        }
        match body[j].get_catcode() {
          Catcode::BEGIN => level += 1,
          Catcode::END => match level.checked_sub(1) {
            Some(l) => level = l,
            None => break,
          },
          _ => {},
        }
      }
      let Some(j) = found else { break };
      out.extend(j..j + delim.len());
      k = j + delim.len();
    } else if matches!(p, GateParam::Plain) {
      while body
        .get(k)
        .is_some_and(|u| u.get_catcode() == Catcode::SPACE)
      {
        k += 1;
      }
      match body.get(k) {
        Some(u) if u.get_catcode() == Catcode::BEGIN => {
          let mut level = 0usize;
          let mut past = None;
          for (j, v) in body.iter().enumerate().skip(k) {
            match v.get_catcode() {
              Catcode::BEGIN => level += 1,
              Catcode::END => {
                level -= 1;
                if level == 0 {
                  past = Some(j + 1);
                  break;
                }
              },
              _ => {},
            }
          }
          let Some(past) = past else { break };
          k = past;
        },
        Some(_) => k += 1,
        None => break,
      }
    } else {
      break;
    }
  }
  out
}

/// How deep the replacement texts a checked body's own definitions call are read ([`vocabulary_is_defined`]); a body
/// past it is refused.
const GATE_DEFINITION_DEPTH: usize = 8;

/// The parameters a `\def`'s parameter text `text` declares, read as tex.web §473-476 reads them (as
/// `parse_def_parameters` does, which reports an ill-formed text, so the gate never calls it): `None` for a text it
/// cannot know before the body runs — one holding an argument of the enclosing macro (an `ARG` token, `#1` of a
/// `\renewcommand{\author}[1]{\expandafter\def\csname…#1\endcsname…}`), a doubled `#`, or parameters out of order.
/// The definition is still stored; its call's arguments are then checked as tokens, which errs toward not replaying.
fn gate_parameters(text: &[Token]) -> Option<Vec<GateParam>> {
  let is_param = |t: &Token| {
    t.get_catcode() == Catcode::PARAM
      || (matches!(t.get_catcode(), Catcode::CS | Catcode::ACTIVE)
        && matches!(lookup_meaning(t), Some(Stored::Token(l)) if l.get_catcode() == Catcode::PARAM))
  };
  let ends_text = |t: &Token| t.get_catcode() == Catcode::ARG || is_param(t);
  let mut out = Vec::new();
  let mut n = 0u8;
  let mut k = 0;
  while k < text.len() {
    let t = &text[k];
    if t.get_catcode() == Catcode::ARG {
      return None;
    }
    if !is_param(t) {
      // the literal text a call must open with
      let start = k;
      while k < text.len() && !ends_text(&text[k]) {
        k += 1;
      }
      out.push(GateParam::Match(text[start..k].to_vec()));
      continue;
    }
    let Some(next) = text.get(k + 1) else {
      // `#{`: the last parameter is delimited by the replacement text's brace
      out.push(GateParam::Other);
      break;
    };
    if next.get_catcode() != Catcode::OTHER
      || next.with_str(|d| d.parse::<u8>().ok()) != Some(n + 1)
    {
      return None;
    }
    n += 1;
    k += 2;
    let start = k;
    while k < text.len() && !ends_text(&text[k]) {
      k += 1;
    }
    if k > start {
      out.push(GateParam::Until(text[start..k].to_vec()));
    } else if k + 1 == text.len() && is_param(&text[k]) {
      // `#n#`: delimited by the replacement text's brace
      out.push(GateParam::Other);
      k += 1;
    } else {
      out.push(GateParam::Plain);
    }
  }
  Some(out)
}

/// After a definer whose next control sequence is `body[at]`, an `\expandafter` or a `\csname`: the index of the
/// control sequence an `\expandafter` chain leads to (`\expandafter\def\expandafter\x\expandafter{\y}` defines `\x`),
/// `None` when the name is made by `\csname` (or the chain ends otherwise).
fn expandafter_definee(body: &[Token], at: usize) -> Option<usize> {
  let mut k = at;
  while body
    .get(k)
    .is_some_and(|u| *u == T_CS!("\\expandafter") || u.get_catcode() == Catcode::SPACE)
  {
    k += 1;
  }
  let real = body.get(k)?;
  (matches!(real.get_catcode(), Catcode::CS | Catcode::ACTIVE) && *real != T_CS!("\\csname"))
    .then_some(k)
}

/// The control sequences a called macro's replacement text `callee` defines when it runs, that are undefined here: the
/// definee of each definer in its live branches ([`live_branches`]), past an `\expandafter` chain (a `\csname`-made name
/// is skipped), and not inside the stored replacement text of a definition it makes (a nested `\def` runs only when that
/// definition is called). A control sequence defined here keeps its meaning for the gate: the scan never shadows it.
fn callee_definees(callee: &[Token]) -> Vec<Token> {
  let callee = live_branches(callee);
  let mut out: Vec<Token> = Vec::new();
  let mut k = 0;
  while k < callee.len() {
    let c = callee[k];
    k += 1;
    if !c.with_str(|s| BODY_DEFINERS.contains(&s)) {
      continue;
    }
    let Some(at) = callee[k..]
      .iter()
      .position(|n| {
        !matches!(
          n.get_catcode(),
          Catcode::BEGIN | Catcode::SPACE | Catcode::OTHER
        )
      })
      .map(|at| k + at)
    else {
      continue;
    };
    let definee = if callee[at] == T_CS!("\\expandafter") || callee[at] == T_CS!("\\csname") {
      expandafter_definee(&callee, at)
    } else {
      matches!(callee[at].get_catcode(), Catcode::CS | Catcode::ACTIVE).then_some(at)
    };
    if let Some(d) = definee {
      for n in std::iter::once(callee[d]).chain(newif_switches(&c, &callee[d])) {
        if lookup_meaning(&n).is_none() && !out.contains(&n) {
          out.push(n);
        }
      }
    }
    // a stored replacement text is not run here
    if let Some(stored) = stored_definition(&callee, &c, at)
      && !c.with_str(|s| s == "\\edef" || s == "\\xdef")
    {
      k = stored.past;
    }
  }
  out
}

/// The switches `\<x>true` and `\<x>false` that `definer` `\newif` also defines with `\if<x>` (latex.ltx:1332-1341;
/// snapshotmfo.cls:346-355's `\author`, 2404.01190); none for another definer.
fn newif_switches(definer: &Token, definee: &Token) -> Vec<Token> {
  if *definer != T_CS!("\\newif") {
    return Vec::new();
  }
  match definee.with_str(conditional_switch_name) {
    (Some(name), _) if name != "case" => {
      vec![T_CS!(s!("\\{name}true")), T_CS!(s!("\\{name}false"))]
    },
    _ => Vec::new(),
  }
}

/// The definition commands whose next control sequence the body defines (`*`, `{` and spaces skipped).
const BODY_DEFINERS: [&str; 19] = [
  "\\def",
  "\\edef",
  "\\gdef",
  "\\xdef",
  "\\let",
  "\\newcommand",
  "\\renewcommand",
  "\\providecommand",
  "\\DeclareRobustCommand",
  "\\newlength",
  "\\newsavebox",
  "\\chardef",
  "\\newdimen",
  "\\newskip",
  "\\newcount",
  "\\newtoks",
  "\\newbox",
  "\\newif",
  // `\futurelet\cs<token1><token2>` lets `\cs` to `<token2>`, as `\let` does (tex.web §1221); `<token1>` then runs
  "\\futurelet",
];

/// `Some(true)`/`Some(false)` for a token meaning `\iftrue`/`\iffalse` — a `\newif` switch's state.
fn switch_state(t: &Token) -> Option<bool> {
  let switch = conditional_of(t)?;
  if switch.cs == T_CS!("\\iftrue") {
    Some(true)
  } else {
    (switch.cs == T_CS!("\\iffalse")).then_some(false)
  }
}

/// `body` without the dead branch of each `\newif` switch, keeping the live one (itself filtered); an
/// unbalanced switch is kept as written, so the gate still checks everything after it. `\unless` inverts
/// the switch it prefixes. A switch is checked on both branches when it is data, not a test — an
/// assignment's operand (`\let\ifX\iftrue`, `\newif\ifX`) — or when the body sets it before testing it
/// (`\Xtrue … \ifX`): its state at deposit time is not the one the body tests.
fn live_branches(body: &[Token]) -> Vec<Token> {
  let mut out = Vec::with_capacity(body.len());
  let mut i = 0;
  while i < body.len() {
    let t = body[i];
    i += 1;
    let Some(mut state) = switch_state(&t) else {
      out.push(t);
      continue;
    };
    if switch_is_operand(&out) || switch_set_before(&t, &out) {
      out.push(t);
      continue;
    }
    // the matching \else and \fi, through nested conditionals (`\unless` prefixes an `\if…`, which counts)
    let (mut depth, mut else_at, mut fi_at) = (0usize, None, None);
    for (k, u) in body.iter().enumerate().skip(i) {
      match lookup_conditional(u) {
        Some(ConditionalType::If) => depth += 1,
        Some(ConditionalType::Else) if depth == 0 && else_at.is_none() => else_at = Some(k),
        Some(ConditionalType::Fi) if depth == 0 => {
          fi_at = Some(k);
          break;
        },
        Some(ConditionalType::Fi) => depth -= 1,
        _ => {},
      }
    }
    let Some(fi) = fi_at else {
      out.push(t);
      continue;
    };
    if out.last() == Some(&T_CS!("\\unless")) {
      out.pop();
      state = !state;
    }
    let live = match (state, else_at) {
      (true, Some(e)) => &body[i..e],
      (true, None) => &body[i..fi],
      (false, Some(e)) => &body[e + 1..fi],
      (false, None) => &body[fi..fi],
    };
    out.extend(live_branches(live));
    i = fi + 1;
  }
  out
}

/// Whether a switch token after `before` is an assignment's operand: the name `\let`, `\newif` or a
/// `\def` defines, or the meaning `\let` copies (`\let\ifX\ifY`, `\let\ifX=\ifY`); or a primitive's operand that is
/// compared or shown, not run ([`unrun_operands`]: `\ifx\ifX\undefined`, `\ifx\x\ifX`, `\string\ifX`; not after
/// `\expandafter\ifx`, which expands the token after it).
fn switch_is_operand(before: &[Token]) -> bool {
  let unrun_before = |t: &Token| {
    [
      r"\let",
      r"\newif",
      r"\def",
      r"\edef",
      r"\gdef",
      r"\xdef",
      r"\ifx",
      r"\ifdefined",
      r"\string",
      r"\meaning",
    ]
    .iter()
    .any(|cs| *t == T_CS!(*cs))
  };
  let is_let = |t: &Token| *t == T_CS!(r"\let");
  let is_expandafter = |t: &Token| *t == T_CS!(r"\expandafter");
  match before {
    [.., e, x] if is_expandafter(e) && *x == T_CS!(r"\ifx") => false,
    [.., e, x, _] if is_expandafter(e) && *x == T_CS!(r"\ifx") => false,
    [.., last] if unrun_before(last) => true,
    [.., l, _] if is_let(l) || *l == T_CS!(r"\ifx") => true,
    [.., l, _, eq] if is_let(l) && eq.get_catcode() == Catcode::OTHER && eq.to_string() == "=" => {
      true
    },
    _ => false,
  }
}

/// Whether the body sets switch `\ifX` (`\Xtrue`/`\Xfalse`) before testing it.
fn switch_set_before(switch: &Token, before: &[Token]) -> bool {
  let name = switch.to_string();
  let Some(name) = name.strip_prefix(r"\if") else {
    return false;
  };
  let (on, off) = (T_CS!(s!("\\{name}true")), T_CS!(s!("\\{name}false")));
  before.iter().any(|t| *t == on || *t == off)
}

/// After a `\begin` at `body[i - 1]`: the index past the matching `\end{E}` when `{E}` names an
/// environment that installs its own commands — its binding marks it `replay_gate_scoped_vocabulary:E`
/// (tikz: `tikzpicture`) — its own `\begin{E}…\end{E}` nesting counted, else `None`. Any other
/// environment's body is checked like the rest: `{titlepage}`, `{center}` run commands that must exist.
fn defined_environment_span(body: &[Token], i: usize) -> Option<usize> {
  let name_of = |at: usize| -> Option<(String, usize)> {
    if body.get(at)?.get_catcode() != Catcode::BEGIN {
      return None;
    }
    let close = (at + 1..body.len()).find(|&k| body[k].get_catcode() == Catcode::END)?;
    Some((
      Tokens::new(body[at + 1..close].to_vec()).to_string(),
      close + 1,
    ))
  };
  let (name, mut k) = name_of(i)?;
  if !lookup_bool(&s!("replay_gate_scoped_vocabulary:{name}")) {
    return None;
  }
  let mut depth = 1usize;
  while k < body.len() {
    let t = body[k];
    k += 1;
    let opens = t == T_CS!("\\begin");
    if (opens || t == T_CS!("\\end"))
      && let Some((n, past)) = name_of(k)
      && n == name
    {
      k = past;
      if opens {
        depth += 1;
      } else {
        depth -= 1;
        if depth == 0 {
          return Some(k);
        }
      }
    }
  }
  None
}

/// The index past what parameter `p` of a no-op macro absorbs from `body[i..]`:
/// an optional match token (`OptionalMatch:*`), an optional `[…]`, or a
/// required balanced group or single token. Only single-token matches and
/// default-free `[…]` optionals are read exactly; anything else under-skips, and
/// the tokens left over stay checked, so the gate errs toward not replaying.
fn skip_no_op_argument(body: &[Token], mut i: usize, p: &Parameter) -> usize {
  while body
    .get(i)
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    i += 1;
  }
  let Some(next) = body.get(i) else {
    return i;
  };
  let group_end =
    |open: usize, is_open: &dyn Fn(&Token) -> bool, is_close: &dyn Fn(&Token) -> bool| {
      let mut depth = 0usize;
      for (k, t) in body.iter().enumerate().skip(open) {
        if is_open(t) {
          depth += 1;
        } else if is_close(t) {
          depth -= 1;
          if depth == 0 {
            return k + 1;
          }
        }
      }
      body.len()
    };
  if p.optional {
    if let Some(m) = p.extra.first() {
      if m.unlist_ref().first() == Some(next) {
        return i + 1;
      }
      return i;
    }
    let (lbrack, rbrack) = (T_OTHER!("["), T_OTHER!("]"));
    if *next == lbrack {
      return group_end(
        i,
        &|t| t.get_catcode() == Catcode::BEGIN || *t == lbrack,
        &|t| t.get_catcode() == Catcode::END || *t == rbrack,
      );
    }
    return i;
  }
  if next.get_catcode() == Catcode::BEGIN {
    return group_end(i, &|t| t.get_catcode() == Catcode::BEGIN, &|t| {
      t.get_catcode() == Catcode::END
    });
  }
  i + 1
}

thread_local! {
  /// The local definitions a replayed class setter made (`\lx@replay@capture`), for [`replay_class_setter`].
  static REPLAY_CAPTURED: RefCell<Vec<(SymStr, Stored)>> =
    const { RefCell::new(Vec::new()) };
  /// The stores the replayed setter's own body defines (`defined_stores`), for `\lx@replay@capture`.
  static REPLAY_BODY_STORES: RefCell<Vec<SymStr>> =
    const { RefCell::new(Vec::new()) };
  /// The class's own helper of the replayed field's store (`class_store_helper`), bound by `\lx@replay@inert`.
  static REPLAY_HELPER: RefCell<Option<(Token, Stored)>> = const { RefCell::new(None) };
  /// `\thefootnote` where a replayed `\maketitle` ended (`\lx@replay@footnote@mark`), for [`keep_the_footnote_mark`].
  // tl: conversion(reset_conversion_caches)
  static REPLAYED_FOOTNOTE_MARK: RefCell<Option<Stored>> = const { RefCell::new(None) };
}

/// Clear per-conversion thread-local caches in `sect05` (`REPLAY_CAPTURED`,
/// `REPLAY_BODY_STORES`, `REPLAY_HELPER`, `KERNEL_TITLE_DEFS`, `cited_title::BLOCK_RUN`)
/// so persistent workers and `arena::reset()` never retain stale definitions or `SymStr`s.
pub(super) fn reset_conversion_caches() {
  REPLAY_CAPTURED.with(|c| c.borrow_mut().clear());
  REPLAY_BODY_STORES.with(|c| c.borrow_mut().clear());
  REPLAY_HELPER.with(|c| *c.borrow_mut() = None);
  REPLAYED_FOOTNOTE_MARK.take();
  replay_boxes::reset();
  let _ = cited_title::take_block_run();
  KERNEL_TITLE_DEFS.with(|c| *c.borrow_mut() = None);
}

/// Run a raw class's own frontmatter setter that the lock refused (`\lx@dropped@<name>`, state.rs) for its side
/// effects, its output discarded: the kernel's `\<name>` keeps the frontmatter, and the class keeps the flags and stores
/// its other code tests (OXIDIZED_DESIGN #482). JINST.cls:755-762 `\renewcommand\author[1]{\global\@authortrue…}` and :819-823
/// `\abstract` (`\global\@abstracttrue`), checked by its `\AtBeginDocument` (:1592-1607, "Some \author{...} should
/// appear", the JHEP family: JHEP copies, CECS); compositio.cls:117-123 `\author[2][]` sets `\@curr@author`, which its
/// `\email`/`\address` (:141-165) require (the CPM family: alggeom, hha, jhrs, jcm, moduli). 564 of run 336's papers,
/// read raw since 62k (OXIDIZED_DESIGN #444); iosart2x.cls:3139-3150's `\author` registers the `\ead` addresses its
/// `\address` prints with `\printead` (71 papers: 1912.00288, 2601.17156). Only a body shaped `[opt]{arg}`, `{arg}`
/// or reading its own arguments (no parameters: given the call's `[opt]{arg}`) whose vocabulary is defined
/// (`body_vocabulary_is_defined`) runs, in a group, with `\thanks`, `\footnote` and `\label` gobbled (the kernel makes
/// the author's notes and labels), not re-entrant; afterwards the kernel's `\@author`/`\@shortauthor` and every store the
/// body `\def`s that does not hold the argument are as before (empty if undefined), so what stays is the class's flags,
/// counters, lists and `\let`s, and the body's stores of the argument, which the title-page code reads as empty
/// (`note_replay_records`; a document's `\gdef\myauth{#1}` read in the body, 77i); an absent optional argument (`opt`
/// empty) takes the class's default.
/// Only the dropped body itself is read for stores (`defined_stores`): a store defined inside an internal it calls is
/// kept, as the amsart `\@dblarg\csname\string\author\endcsname` wrapper's `\\author` sets them (cmfne.cls:462-483
/// `\firstshortauthor`, which its `\enddoc@text` prints at the end of the document, 2210.02246; the class's own
/// `\maketitle`, which would print them again, is refused).
/// A replay that raises an error is dropped with its diagnostics (Info), as the `\maketitle` deposit is, and with
/// every assignment it made (`AssignmentJournalGuard::rollback`): a setter that stopped half-way leaves no half-built
/// state (jsty3-author.sty:542's xparse `\author`, whose expl3 author list its printer then looped over 991 times:
/// 2607.24171). Perl never runs a refused definition (State.pm:502-517).
fn replay_class_setter(name: &str, opt: Tokens, arg: Tokens) -> Result<()> {
  replay_dropped_class_code(name, ReplayOf::Setter(opt, arg), &[]).map(drop)
}

/// The records of the class's refused `\<name>` (`\lx@dropped@<name>` and `\<name>:redefined<suffix>`, state.rs
/// `REFUSAL_RECORD_SUFFIXES`), hidden while a copy of the setter taken before the refusal runs (`\lx@setter@as@copied`)
/// and put back when it ends, by error too.
struct HiddenRefusal {
  name:            String,
  dropped:         Token,
  dropped_meaning: Option<Stored>,
  values:          Vec<(String, Stored)>,
}

impl HiddenRefusal {
  fn new(name: &str) -> Self {
    let dropped = T_CS!(s!("\\lx@dropped@{name}"));
    let dropped_meaning = lookup_meaning(&dropped);
    if dropped_meaning.is_some() {
      assign_meaning(&dropped, Stored::None, Some(Scope::Global));
    }
    let mut values = Vec::new();
    for suffix in REFUSAL_RECORD_SUFFIXES {
      let key = s!("\\{name}:redefined{suffix}");
      if let Some(value) = lookup_value(&key).filter(|v| !matches!(v, Stored::None)) {
        assign_value(&key, Stored::None, Some(Scope::Global));
        values.push((key, value));
      }
    }
    HiddenRefusal {
      name: name.to_string(),
      dropped,
      dropped_meaning,
      values,
    }
  }
}

impl Drop for HiddenRefusal {
  fn drop(&mut self) {
    // A refusal the body itself made meanwhile is newer and stays, its dropped body with it; the other records only
    // accumulate (`note_redefined`), so the older ones it left unset come back (an older `@class`, `@default`).
    let newer = lookup_bool(&s!("\\{}:redefined", self.name));
    if let Some(meaning) = self.dropped_meaning.take()
      && !newer
    {
      assign_meaning(&self.dropped, meaning, Some(Scope::Global));
    }
    for (key, value) in self.values.drain(..) {
      if !newer || lookup_value(&key).is_none_or(|v| matches!(v, Stored::None)) {
        assign_value(&key, value, Some(Scope::Global));
      }
    }
  }
}

/// The refused class environment's begin code (`\lx@dropped@<name>` of no parameters, from the class's
/// `\newenvironment`/`\renewenvironment`), replayed at the head of the kernel's environment body
/// ([`replay_dropped_class_code`] without a call): its output discarded, what it binds in its plain groups — new
/// meanings and changes to existing ones, `\let\section\absection` — held in the group the kernel's body is read in,
/// and ended with it, as in TeX, where latex.ltx's `\begin` reads the begin code inside the environment's group
/// (frontiersFPHY.cls:516-524: 1508.06756, 1805.07007, 1902.06410; bioinfo.cls:495-500: 1406.7114, 0901.4589;
/// 4arXiv: 1404.0027). The class's own `\begingroup` in it (frontiersFPHY.cls:520) opens a frame of the replay whose
/// bindings are kept with the others: its `\endgroup` is in the class's end code, so its extent is the environment's
/// and holding them in the environment's group keeps it; the replay then closes it. A frame an environment or a mode
/// opened (a `\quotation`, `\begin{center}`) keeps the kernel's own machinery and is not kept. `keep_out`: names
/// the caller defines for the body itself (`\lx@abstract@class@setters`'s keywords setters). OXIDIZED_DESIGN #482.
pub(crate) fn replay_class_begin_code(name: &str, keep_out: &[SymStr]) -> Result<()> {
  replay_dropped_class_code(name, ReplayOf::BeginCode, keep_out).map(drop)
}

/// A locked binding's environment that a class's refused copy redefined (`\lx@dropped@<name>`,
/// `\lx@dropped@end<name>`): the copy's begin code, given the call's optional argument (`opt`; none: the copy's
/// default), and its end code run for their effects as `replay_class_begin_code` does, so what the begin code saves
/// the end code restores (asl.cls:5261-5274 `\let\oldqedsymbol\qedsymbol` … `\global\let\qedsymbol\oldqedsymbol`,
/// 2108.03574); a `\gdef` either makes stays, as in TeX (no frontmatter store here to put back).
pub fn replay_class_environment_begin(name: &str, opt: Option<Tokens>) -> Result<()> {
  let ran = replay_dropped_class_code(name, ReplayOf::EnvironmentBegin(opt), &[])?;
  let ran = ran.map_or(Stored::Bool(false), Stored::Tokens);
  push_value(&s!("lx_class_begin_code_ran:{name}"), ran)
}

/// [`replay_class_environment_begin`]'s end code, run where the binding's environment ends, inside its group, when its
/// begin code ran clean: an end code alone would restore what no begin code saved (`\oldqedsymbol` undefined).
pub fn replay_class_environment_end(name: &str) -> Result<()> {
  if let Some(Stored::Tokens(reopen)) = pop_value(&s!("lx_class_begin_code_ran:{name}"))? {
    replay_dropped_class_code(name, ReplayOf::EnvironmentEnd(reopen), &[])?;
  }
  Ok(())
}

/// What [`replay_dropped_class_code`] replays: a refused setter given the call's `[opt]{arg}`, a refused `{abstract}`'s
/// begin code, or a locked binding environment's refused begin code (with the call's optional argument, if any) or end
/// code (reopening the groups its begin code left open).
enum ReplayOf {
  Setter(Tokens, Tokens),
  BeginCode,
  EnvironmentBegin(Option<Tokens>),
  EnvironmentEnd(Tokens),
}

/// NFSS's record of the current font (latex.ltx:10519-10535 `\f@family`…, `\fontsize`'s `\f@size`, the size
/// commands' `\@currsize`): a replayed begin code's font is its layout, discarded with its output, so its record of
/// that font is not kept either — the next `\bfseries` in the body would select the class's family from it
/// (frontiersFPHY.cls:521 `\fontfamily{\sfdefault}…\selectfont`: the run-in labels alone sans serif, 1508.06756).
fn is_font_state(key: SymStr) -> bool {
  const FONT_STATE: [&str; 11] = [
    "\\f@encoding",
    "\\f@family",
    "\\f@series",
    "\\f@shape",
    "\\f@size",
    "\\f@baselineskip",
    "\\f@linespread",
    "\\tf@size",
    "\\sf@size",
    "\\ssf@size",
    "\\@currsize",
  ];
  FONT_STATE.iter().any(|cs| meaning_key(&T_CS!(cs)) == key)
}

/// A binding's record of `part`, the text the parameterless macro `name` prints for a store the frontmatter carries:
/// it joins `lx_replay_records`, which `\lx@replay@records` takes out of the macro in the title-page deposit and
/// replay (`\lx@deposit@maketitle`) as it does a refused setter's record (`note_replay_records`), at its `nth` match
/// there (0: the first). an.cls v1.03's label before its abstract store (`\noindent{\bfseries\abstractname}\ \@abstract`,
/// an_cls.rs; astro-ph0306340).
pub fn note_title_page_part(name: &str, part: Tokens, nth: usize) {
  let mut records = match lookup_value("lx_replay_records") {
    Some(Stored::VecDequeStored(records)) => records,
    _ => VecDeque::new(),
  };
  records.push_back(Stored::VecDequeStored(VecDeque::from([
    Stored::String(pin(name)),
    Stored::Tokens(part),
    Stored::Int(nth as i64),
  ])));
  assign_value(
    "lx_replay_records",
    Stored::VecDequeStored(records),
    Some(Scope::Global),
  );
}

/// After a kept replay of a refused class setter: what the replay added to each macro it changed (`assigned`, its
/// journal's meanings with their values before) that is now a parameterless token list — the tail it appended to the
/// value before (`\g@addto@macro`, `\appto`), the head it prepended, the text it inserted between the two (before a
/// list's end sentinel), or, when it overwrote the macro, the whole new value — when that part holds the call's
/// argument `arg`: the class's own record of the value the kernel's setter gave
/// the frontmatter. Each joins `lx_replay_records` (name, part), which `\lx@replay@records` takes out of the macro in
/// the title-page deposit and replay (`\lx@deposit@maketitle`); what other code put in the same macro stays (an
/// affiliation a second class setter appends to the author list). `skip`: the kernel's stores, put back, no records.
/// Returns the macros recorded, which the replay leaves set (77i).
fn note_replay_records(
  assigned: &[(SymStr, Option<Stored>)],
  arg: &Tokens,
  skip: &[SymStr],
) -> Vec<SymStr> {
  let mut records = match lookup_value("lx_replay_records") {
    Some(Stored::VecDequeStored(records)) => records,
    _ => VecDeque::new(),
  };
  let mut recorded = Vec::new();
  for (key, part) in assigned_parts_holding(assigned, arg, skip, false) {
    records.push_back(Stored::VecDequeStored(VecDeque::from([
      Stored::String(pin(with(key, ToString::to_string))),
      Stored::Tokens(Tokens::new(part)),
    ])));
    recorded.push(key);
  }
  assign_value(
    "lx_replay_records",
    Stored::VecDequeStored(records),
    Some(Scope::Global),
  );
  recorded
}

/// The tokens of `toks` a record compares ([`assigned_parts_holding`]): its ink, without spaces; `characters`, its
/// characters alone — no control sequence, brace or space —, for a part an `\xdef` made, whose robust commands it
/// expanded (`\protected@xdef`'s `\protect`, our `\`` as `\lxaccentgrave`: iau.cls:1515's `\affiliation`, 2510.16758).
fn record_ink(toks: &[Token], characters: bool) -> Vec<Token> {
  toks
    .iter()
    .copied()
    .filter(|t| match t.get_catcode() {
      Catcode::SPACE => false,
      Catcode::CS | Catcode::ACTIVE | Catcode::BEGIN | Catcode::END => !characters,
      _ => true,
    })
    .collect()
}

/// The parameter text of a macro that takes no argument: none, or delimiter tokens alone (tex.web §473-476;
/// aaai25.sty:72 `\def \affiliations_{…}`, which its `\@maketitle` calls as `\affiliations_`); `None` when it takes one.
pub(crate) fn no_argument_parameter_text(d: &Expandable) -> Option<Vec<Token>> {
  let Some(params) = d.get_parameters() else {
    return Some(Vec::new());
  };
  let mut text = Vec::new();
  for p in params.get_parameters() {
    if !with(p.name, |n| n == "Match") {
      return None;
    }
    text.extend(p.extra.iter().flat_map(|t| t.unlist_ref().iter().copied()));
  }
  Some(text)
}

/// The body of a token-list macro that takes no argument ([`no_argument_parameter_text`]), an empty one stored as `None`:
/// the value a class's store holds.
pub(crate) fn no_argument_body(m: Option<&Stored>) -> Option<Vec<Token>> {
  let Some(Stored::Expandable(d)) = m else {
    return None;
  };
  no_argument_parameter_text(d)?;
  match d.get_expansion() {
    None => Some(Vec::new()),
    Some(ExpansionBody::Tokens(body)) => Some(body.unlist_ref().to_vec()),
    Some(_) => None,
  }
}

/// The value of the store `cs` ([`no_argument_body`]: a delimited `\affiliations_` too).
pub(crate) fn no_argument_value(cs: &Token) -> Option<Vec<Token>> {
  no_argument_body(lookup_definition_stored(cs).ok().flatten().as_ref())
}

/// The delimiters of the store `cs`, which a definition of its value repeats ([`no_argument_parameter_text`]).
pub(crate) fn no_argument_delimiters(cs: &Token) -> Vec<Token> {
  match lookup_definition_stored(cs) {
    Ok(Some(Stored::Expandable(d))) => no_argument_parameter_text(&d).unwrap_or_default(),
    _ => Vec::new(),
  }
}

/// Of the meanings an assignment journal saw assigned (`assigned`, each with its value before), the token-list macros
/// that take no argument ([`no_argument_body`]; not `skip`) whose new part holds `arg` ([`record_ink`], its `characters` alone when asked): each macro's key and that part — the old
/// value's longest common prefix and suffix stay, and the middle between them is what the assignments put in (a tail
/// appended, a head prepended, text inserted before a sentinel: `\def\tp@tmp##1\tp@end{\gdef\tp@block{##1#1\tp@end}}`),
/// or the whole new value when the old one does not split that way. The class's own records of an argument
/// ([`note_replay_records`]; frontmatter_stores.rs `\lx@displaced@end`).
pub(crate) fn assigned_parts_holding(
  assigned: &[(SymStr, Option<Stored>)],
  arg: &Tokens,
  skip: &[SymStr],
  characters: bool,
) -> Vec<(SymStr, Vec<Token>)> {
  let arg = record_ink(arg.unlist_ref(), characters);
  let mut parts = Vec::new();
  if arg.is_empty() {
    return parts;
  }
  for (key, before) in assigned {
    let name = with(*key, ToString::to_string);
    if !name.starts_with('\\') || skip.contains(key) {
      continue;
    }
    let cs = T_CS!(&name);
    let now = lookup_meaning(&cs);
    if same_meaning(now.as_ref(), before.as_ref()) {
      continue;
    }
    let Some(now) = no_argument_body(now.as_ref()) else {
      continue;
    };
    let part = match no_argument_body(before.as_ref()) {
      Some(old) if now.len() >= old.len() => {
        let prefix = now.iter().zip(&old).take_while(|(a, b)| a == b).count();
        let suffix = now
          .iter()
          .rev()
          .zip(old.iter().rev())
          .take(old.len() - prefix)
          .take_while(|(a, b)| a == b)
          .count();
        if prefix + suffix == old.len() {
          now[prefix..now.len() - suffix].to_vec()
        } else {
          now
        }
      },
      _ => now,
    };
    let held = record_ink(&part, characters);
    if held.len() >= arg.len() && held.windows(arg.len()).any(|w| w == arg.as_slice()) {
      parts.push((*key, part));
    }
  }
  parts
}

/// [`replay_class_setter`], [`replay_class_begin_code`] and the class environment code of
/// [`replay_class_environment_begin`] and [`replay_class_environment_end`] (`of`). Whether it ran and was kept whole,
/// with the openers of the groups it left open.
fn replay_dropped_class_code(
  name: &str,
  of: ReplayOf,
  keep_out: &[SymStr],
) -> Result<Option<Tokens>> {
  let setter = matches!(of, ReplayOf::Setter(..));
  let environment = matches!(
    of,
    ReplayOf::EnvironmentBegin(_) | ReplayOf::EnvironmentEnd(_)
  );
  let (reopen, subject) = match of {
    ReplayOf::EnvironmentEnd(ref reopen) => (reopen.clone(), s!("\\{name}'s end code")),
    _ => (Tokens::default(), s!("\\{name}")),
  };
  // (a refused `\newenvironment`/`\renewenvironment` keeps its code without marking the command redefined:
  // the record is enough for a begin code)
  if (setter && !lookup_bool(&s!("\\{name}:redefined"))) || lookup_bool("lx_replaying_class_setter")
  {
    return Ok(None);
  }
  // the kernel's part of a call whose class command just ran in place: on the cover (`titlepage_class_run`), or after
  // the document body began (`sealed_storing_run`)
  if setter && lookup_string("lx_sealed_class_ran") == name {
    assign_value(
      "lx_sealed_class_ran",
      Stored::String(pin("")),
      Some(Scope::Global),
    );
    return Ok(None);
  }
  let begin_code = !setter;
  let dropped_name = if matches!(of, ReplayOf::EnvironmentEnd(_)) {
    s!("\\lx@dropped@end{name}")
  } else {
    s!("\\lx@dropped@{name}")
  };
  let dropped = T_CS!(&dropped_name);
  let Some((takes_opt, mut stores)) = dropped_class_code(&dropped_name, name, environment) else {
    return Ok(None);
  };
  if environment {
    stores.clear();
  }
  // a begin code is read with no arguments (an environment's: or optional ones alone, each its default unless the
  // call's own is handed to it, below): a mandatory one would take the environment's body
  let optional_alone = |q: &Parameter| environment && q.name == pin!("Optional");
  if begin_code
    && !matches!(lookup_meaning(&dropped), Some(Stored::Expandable(d))
      if d.get_parameters().is_none_or(|p| p.get_parameters().iter().all(optional_alone)))
  {
    return Ok(None);
  }
  if begin_code
    && let Some(Stored::Expandable(d)) = lookup_meaning(&dropped)
    && let Some(ExpansionBody::Tokens(body)) = d.get_expansion()
    && (tail_reads_ahead(body.unlist_ref())
      || delimiter_reads_ahead(body.unlist_ref())
      || collects_the_body(body))
  {
    return Ok(None);
  }
  let (opt, arg, environment_opt) = match of {
    ReplayOf::Setter(opt, arg) => (opt, arg, None),
    ReplayOf::EnvironmentBegin(opt) if takes_opt => (Tokens::default(), Tokens::default(), opt),
    _ => Default::default(),
  };
  // A class `\abstract` keeps nothing of its text the kernel needs (JINST.cls:819-823 sets `\@abstracttrue`; the store
  // is restored below), and a body that typesets it would step its counters (uwthesis.cls:805-839): it gets none.
  let arg = if name == "abstract" {
    Tokens::default()
  } else {
    arg
  };
  // In a group whose kernel frontmatter is inert (`\lx@replay@inert`: a body that calls a saved kernel `\author`,
  // authoraftertitle.sty:11-15 `\let\Originalauthor\author`, would add every author twice), notes, marks and labels
  // gobbled, and the footnote and equation counters as they were. The frontmatter fallback a sectioning command runs
  // (`\lx@startsection@hook`) is inert too: paper.cls:624's `\def\abstract{\small\subsubsection*{\abstractname}}`, replayed
  // for jheppub's one-argument `\abstract{…}` in the preamble, emitted the title and authors there, where they were
  // lost, and disabled the document's `\maketitle` (2012.12760, 2207.06852: the rawclasses lever).
  let mut replay = mouth::tokenize_internal(
    r"{\lx@replay@inert\let\lx@frontmatter@fallback\relax\let\maybe@end@abstract\relax\let\thanks\@gobble\let\footnote\@gobble\let\footnotemark\relax\let\label\@gobble\xdef\lx@replay@counts{\global\c@footnote=\the\c@footnote\relax\global\c@equation=\the\c@equation\relax}",
  )
  .unlist();
  // The body in a group of its own inside the replay's: what it defines locally there (`\lx@replay@capture`) is what
  // it would define where the call stands, as in TeX, where the class's setter runs in no group of its own.
  replay.push(T_BEGIN!());
  // (an end code closes the groups its begin code left open, which the begin replay closed: tex.web §1063-1064)
  replay.extend(reopen.unlist());
  replay.push(dropped);
  if begin_code {
    // (the call's optional argument, braced as TeX's `[…]` reading strips: tex.web §400)
    if let Some(opt) = environment_opt {
      replay.extend([T_OTHER!("["), T_BEGIN!()]);
      replay.extend(opt.unlist());
      replay.extend([T_END!(), T_OTHER!("]")]);
    }
    // A begin code may leave its own groups open for the end code to close (frontiersFPHY.cls:520 `\begingroup`): the
    // replay's braces are not read after it, where they would meet that group (TeX's "Extra }"); its frames, the
    // replay's two with them, are closed below as a body's unclosed groups are, and the counters put back after.
    replay.push(T_CS!("\\lx@replay@capture@changes"));
  } else {
    if takes_opt && !opt.is_empty() {
      replay.push(T_OTHER!("["));
      replay.extend(opt.unlist());
      replay.push(T_OTHER!("]"));
    }
    replay.push(T_BEGIN!());
    replay.extend(arg.unlist_ref().iter().copied());
    replay.push(T_END!());
    replay.push(T_CS!("\\lx@replay@capture"));
    replay.push(T_END!());
    replay.push(T_END!());
    replay.push(T_CS!("\\lx@replay@counts"));
  }
  // The stores stay as they were: the kernel's (JINST.cls:757-761 `\xdef`s `\@author`, its layout of every author so
  // far, which `\lx@author@flush` would then hand to the previous author as an author-block row) and those the body
  // itself defines (`\gdef\abstract@cs{…}`, JINST.cls:820), which the class's title layout prints — the kernel is the
  // one source of the frontmatter, and a store the body would define is empty if it was undefined (state.rs, the
  // dropped setter's internals; afthesis.cls:520) — save a body store that now holds the argument (below).
  let mut kernel_stores = vec![T_CS!("\\@author"), T_CS!("\\@shortauthor")];
  struct ReplayBuffersGuard;
  impl Drop for ReplayBuffersGuard {
    fn drop(&mut self) {
      REPLAY_BODY_STORES.with(|c| c.borrow_mut().clear());
      REPLAY_CAPTURED.with(|c| c.borrow_mut().clear());
      REPLAY_HELPER.with(|c| *c.borrow_mut() = None);
    }
  }
  let _replay_guard = ReplayBuffersGuard;
  if !begin_code {
    REPLAY_HELPER.with(|c| *c.borrow_mut() = class_store_helper(name));
  }
  REPLAY_BODY_STORES.with(|c| *c.borrow_mut() = stores.iter().map(meaning_key).collect());
  kernel_stores.extend(stores);
  let saved: Vec<Option<Stored>> = kernel_stores.iter().map(lookup_meaning).collect();
  // …and the boxes the body itself fills (`filled_boxes`): memo-l.cls:79-84's begin code `\global\setbox\abstractbox=
  // \vtop\bgroup…` keeps its layout of the abstract, which its `\tableofcontents` (:89-93) prints when the box is not
  // void — a second abstract, of the header alone (1409.3892). A box filled elsewhere in the code: `replay_boxes`, below
  let boxes = match lookup_meaning(&dropped) {
    Some(Stored::Expandable(d)) => match d.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => filled_boxes(body.unlist_ref()),
      _ => Vec::new(),
    },
    _ => Vec::new(),
  };
  let saved_boxes: Vec<Option<Stored>> = boxes.iter().map(|key| lookup_value(key)).collect();
  // …and the lock's own record of the class's definition: a `\let\abstract…` or `\def\author…` the body itself
  // makes is refused again, globally (state.rs), and would replace it.
  let lock_keys = [
    s!("\\{name}:redefined"),
    s!("\\{name}:redefined@nargs"),
    s!("\\{name}:redefined@class"),
    s!("\\{name}:redefined@document"),
  ];
  let lock_values: Vec<Option<Stored>> = lock_keys.iter().map(|k| lookup_value(k)).collect();
  let dropped_meaning = lookup_meaning(&dropped);
  let depth = get_frame_depth();
  // the body's own group, inside the replay's (`\lx@replay@capture@changes`)
  AssignValue!("lx_replay_body_depth" => Stored::Int(depth as i64 + 2), Some(Scope::Global));
  AssignValue!("lx_replaying_class_setter" => true, Some(Scope::Global));
  let hold = util::logger::DiagnosticsHold::begin();
  let journal = begin_assignment_journal();
  let list_ids = list_id_counters();
  let start = TitleRunStart::take();
  // The class's code, read as the class's: a `\def\author…` the body makes stays refused (state.rs
  // `install_definition`), not a document override.
  let result = with_origin(DefinitionOrigin::File, || digest(Tokens::new(replay)));
  let ran_away = start.ran_away(result.is_err())?;
  let left_open = get_frame_depth().saturating_sub(depth + 2);
  // A body that read past the replay's closing brace, or opened a `\begingroup`, an environment or a mode switch
  // (minipage) it does not close, leaves groups open: each is closed whatever its kind (a setter has no reason to
  // leave one), and with the replay's own group its bindings end (`\lx@replay@inert`, the gobbled notes). Closed in a
  // reading context and box list of their own, discarded: an `\aftergroup` token or a group-end box (`{center}`'s
  // `\@add@centering`) of a frame closed here belongs to the replay, not to the document.
  let mut kinds = Vec::new();
  let unwound = reading_from_mouth(Mouth::default(), || {
    new_local_box_list();
    while get_frame_depth() > depth {
      let before = get_frame_depth();
      let nobox = lookup_bool("groupNonBoxing");
      kinds.push(nobox);
      if pop_stack_frame(nobox).is_err() || get_frame_depth() >= before {
        break;
      }
    }
    expire_local_box_list();
    Ok(())
  });
  let unwound = if begin_code && unwound.is_ok() {
    digest(Tokens!(T_CS!("\\lx@replay@counts"))).map(|_| ())
  } else {
    unwound
  };
  // An erring replay is undone, a clean one kept. A rollback that cannot apply (the body closed a frame of the
  // document's, or the journal was not open) leaves the replay's assignments, so its diagnostics stay too.
  let mut undone = false;
  let mut assigned: Vec<(SymStr, Option<Stored>)> = Vec::new();
  let mut refilled: Vec<(SymStr, Option<Stored>)> = Vec::new();
  if let Some(journal) = journal {
    if begin_code || name == "abstract" {
      refilled = replay_boxes::refilled(&journal, begin_code);
    }
    if ran_away || (result.is_ok() && hold.errors_raised() > 0) {
      undone = journal.rollback();
      if undone {
        refilled.clear();
      }
    } else {
      assigned = journal.assigned(TableName::Meaning);
      journal.keep();
    }
  }
  let list_ids_restored = restore_list_id_counters(&list_ids);
  // groups left open, or groups of the document the body closed (a stray `\egroup` closing the replay's group
  // early, whose own `}` then closed the document's `{frontmatter}`)
  let unbalanced = get_frame_depth() as isize - depth as isize;
  // What a clean replay first defined locally (a command or switch it creates; not its changes to what was defined
  // already — pos.sty's `\seq_put_right:Nn` on the class's author seq, which the deposited title page would print a
  // second time: perfect_kernel_batch56::class_maketitle_replay_that_errors_is_dropped) is made again where the call
  // stands, before the stores are put back below:
  // MastersDoctoralThesis.cls:218 `\DeclareDocumentCommand{\author}{m}{\newcommand{\authorname}{#1}…}`, which the
  // document prints (2603.21941, 2312.06150, 2011.02318: "I, \authorname, declare…"), revtex4.cls's `\@author@def`
  // `\@booleanfalse\collaboration@sw` (`\let`), which its `\affiliation` tests (qm2008_abs.cls, snp.cls, jasatex.cls:
  // 0805.2253, 0806.0481, 0805.4759). Meanings only; none of an erring or unbalanced replay.
  let captured = REPLAY_CAPTURED.with(|c| std::mem::take(&mut *c.borrow_mut()));
  let mut held: Vec<SymStr> = Vec::new();
  if result.is_ok() && hold.errors_raised() == 0 && unbalanced == 0 {
    for (key, meaning) in captured {
      // (nor the state of a list it opens, discarded with the output: imsart.sty's `{proof}`, `\trivlist\item[…]`;
      // 2606.00181)
      if keep_out.contains(&key)
        || (begin_code && (is_font_state(key) || sect06::is_list_state(key)))
      {
        continue;
      }
      assign_internal(TableName::Meaning, key, meaning, Some(Scope::Local));
      held.push(key);
    }
  }
  AssignValue!("lx_replaying_class_setter" => false, Some(Scope::Global));
  for (key, value) in lock_keys.iter().zip(lock_values) {
    if let Some(value) = value {
      assign_value(key, value, Some(Scope::Global));
    }
  }
  // propagated only once the replay flag and the locks are back, so a failed restore cannot leave later replays skipped
  list_ids_restored?;
  if let Some(meaning) = dropped_meaning
    && !same_meaning(lookup_meaning(&dropped).as_ref(), Some(&meaning))
  {
    assign_meaning(&dropped, meaning, Some(Scope::Global));
  }
  for (key, value) in boxes.iter().zip(saved_boxes) {
    assign_value(key, value.unwrap_or(Stored::None), Some(Scope::Global));
  }
  for (key, value) in refilled {
    assign_value_sym(key, value.unwrap_or(Stored::None), Some(Scope::Global));
  }
  // The class's own record of the field's value — a list the body appended the call's argument to, vmsta.cls:296-315's
  // `\g@addto@macro\@@@authors{…\name@m@front{#2}…}`, which its `\maketitle` (:534-545, its `\appto` at :691) prints —
  // is the frontmatter's field (`note_replay_records`): the title-page deposit and replay take out what the replay added,
  // as they null `\@author` (1506.02940 printed its author and affiliation a second time), and keep what other code
  // added to the same list. Read before the stores are put back: a store the body itself defines that now holds the
  // argument is such a record too, and stays set, as TeX leaves it — a document's `\renewcommand\author[1]{\gdef
  // \myauth{#1}…}` read back in the body ("Written by \myauth.", silent-loss #7) — while the title-page code reads it
  // as empty. The kernel's own `\@author`/`\@shortauthor` are the frontmatter's and are put back.
  let kernel_keys = [
    meaning_key(&kernel_stores[0]),
    meaning_key(&kernel_stores[1]),
  ];
  let recorded = if !begin_code && result.is_ok() && hold.errors_raised() == 0 {
    note_replay_records(&assigned, &arg, &kernel_keys)
  } else {
    Vec::new()
  };
  for (cs, meaning) in kernel_stores.iter().zip(saved) {
    if recorded.contains(&meaning_key(cs)) {
      continue;
    }
    // only what the body changed past its group (a global `\gdef`/`\xdef`): a store a group of the document holds
    // locally stays local (iosart2x's `\author`s inside `{frontmatter}`), and so does what a begin code bound in its
    // own groups, held in the environment's above — its extent is the body's, as in TeX (`\def\abstracthead{X}`,
    // which the body prints). A begin code's `\gdef` is still put back: SolarPhysics.cls:909's `\gdef\@abstract{…}`,
    // which its title layout prints (1209.2208).
    if same_meaning(lookup_meaning(cs).as_ref(), meaning.as_ref())
      || (begin_code && held.contains(&meaning_key(cs)))
    {
      continue;
    }
    let meaning = meaning.or_else(|| {
      Expandable::new(
        *cs,
        None,
        Some(ExpansionBody::Tokens(Tokens::new(Vec::new()))),
        None,
      )
      .ok()
      .map(|empty| Stored::Expandable(Rc::new(empty)))
    });
    assign_meaning(cs, meaning.unwrap_or(Stored::None), Some(Scope::Global));
  }
  if let Err(err) = result
    && !ran_away
  {
    hold.commit();
    return Err(err);
  }
  let errors = hold.errors_raised();
  if ran_away {
    hold.discard();
    Info!(
      "ignore",
      s!("\\{name}"),
      s!(
        "The refused {subject}'s replay ran away: its diagnostics were dropped, its assignments {}",
        if undone {
          "undone"
        } else {
          "could not be undone"
        }
      )
    );
  } else if errors > 0 && undone {
    hold.discard();
    Info!(
      "ignore",
      s!("\\{name}"),
      s!(
        "The refused {subject}'s replay raised {errors} error(s): its diagnostics and assignments were undone"
      )
    );
  } else {
    hold.commit();
    if errors > 0 {
      Info!(
        "ignore",
        s!("\\{name}"),
        s!(
          "The refused {subject}'s replay raised {errors} error(s) and could not be undone (its groups changed)"
        )
      );
    }
  }
  unwound?;
  if unbalanced != 0 {
    let what = if unbalanced > 0 {
      s!("left {unbalanced} group(s) open that could not be closed")
    } else {
      s!("closed {} group(s) of the document", -unbalanced)
    };
    Error!(
      "unexpected",
      s!("\\{name}"),
      s!("The class's own {subject}, replayed, {what}"),
      current_frame_message()
    );
  }
  // the groups the code left open, bottom first, as `\begingroup` or `{` (an environment's `\end` then finds no
  // `\@currenvir` of its own and errs: undone)
  let reopen = kinds.iter().take(left_open).rev();
  let reopen = reopen.map(|&nobox| {
    if nobox {
      T_CS!("\\begingroup")
    } else {
      T_BEGIN!()
    }
  });
  Ok((!ran_away && errors == 0 && unbalanced == 0).then(|| Tokens::new(reopen.collect())))
}

/// The list-id counters of the levels defined now (`\c@@itemize<r>`, which each list's opening steps: Perl
/// latex_constructs.pool.ltxml:1327-1359), each with its `\@@itemize<r>@ID`.
fn list_id_counters() -> Vec<(RegisterValue, Option<Stored>)> {
  (1..)
    .map_while(|level| {
      let ctr = s!("@itemize{}", roman!(level));
      let value = lookup_register_quiet(&s!("\\c@{ctr}"))?;
      Some((value, lookup_meaning(&T_CS!(s!("\\@{ctr}@ID")))))
    })
    .collect()
}

/// A replay's discarded lists number no ids: the counters go back to `saved` ([`list_id_counters`]), a level the
/// replay first reached to none stepped.
fn restore_list_id_counters(saved: &[(RegisterValue, Option<Stored>)]) -> Result<()> {
  for (level, now) in list_id_counters().into_iter().enumerate() {
    let ctr = s!("@itemize{}", roman!(level + 1));
    let (value, id) = saved.get(level).cloned().unwrap_or_else(|| {
      let zero = Expandable::new(
        T_CS!(s!("\\@{ctr}@ID")),
        None,
        Some(ExpansionBody::Tokens(Tokens!(T_OTHER!("0")))),
        None,
      );
      (
        RegisterValue::Number(Number(0)),
        zero.ok().map(|z| Stored::Expandable(Rc::new(z))),
      )
    });
    if now.0 != value {
      assign_register(&s!("\\c@{ctr}"), value, Some(Scope::Global), Vec::new())?;
      if let Some(id) = id {
        assign_meaning(&T_CS!(s!("\\@{ctr}@ID")), id, Some(Scope::Global));
      }
    }
  }
  Ok(())
}

/// A raw class's `\@<name>` taking parameters is its refused setter's helper, not LaTeX's store (latex.ltx
/// `\gdef\@author{#1}`): bullsrsl.cls:326-327 (2312.08217, 2607.02675), beilstein.cls:586-588. OD #482.
fn class_store_helper(name: &str) -> Option<(Token, Stored)> {
  let store = T_CS!(s!("\\@{name}"));
  let kept = s!("lx_class_store_helper:{name}");
  match lookup_definition_stored(&store).ok().flatten() {
    Some(Stored::Expandable(d))
      if d
        .get_parameters()
        .is_some_and(|p| !p.get_parameters().is_empty()) =>
    {
      if d.get_origin() == DefinitionOrigin::File {
        assign_value(&kept, Stored::Expandable(d), Some(Scope::Global));
      } else {
        // a binding's own helper now: a class helper recorded earlier is stale
        assign_value(&kept, Stored::None, Some(Scope::Global));
      }
      None
    },
    _ => lookup_value(&kept).map(|helper| (store, helper)),
  }
}

/// The class's own definition of `\<name>` that the lock refused (`\lx@dropped@<name>`, state.rs), when a call can be
/// handed to it: shaped `{arg}`, `[opt]{arg}` or reading its own arguments (no parameters: given the call's
/// `[opt]{arg}`), with its vocabulary defined (`body_vocabulary_is_defined`). Whether it takes the optional argument,
/// and the stores its body defines.
fn dropped_class_setter(name: &str) -> Option<(bool, Vec<Token>)> {
  dropped_class_code(&s!("\\lx@dropped@{name}"), name, false)
}

/// [`dropped_class_setter`] of the refused code `dropped` (a begin or end code of the environment `name` when
/// `environment`, whose begin code may take optional arguments alone).
fn dropped_class_code(dropped: &str, name: &str, environment: bool) -> Option<(bool, Vec<Token>)> {
  let Some(Stored::Expandable(d)) = lookup_meaning(&T_CS!(dropped)) else {
    return None;
  };
  let shape: Vec<SymStr> = d
    .get_parameters()
    .map(|p| p.get_parameters().iter().map(|q| q.name).collect())
    .unwrap_or_default();
  let takes_opt = match shape.as_slice() {
    // a body that reads its own arguments (iosart2x.cls:3139 `\def\author{\@ifnextchar[…}`; an xparse command's
    // wrapper, RecipeBook.cls:284 `\RenewDocumentCommand{\title}{O{…} m}`) gets the call's
    [] => true,
    [p] if *p == pin!("Plain") => false,
    [o, p] if *o == pin!("Optional") && *p == pin!("Plain") => true,
    [o] if environment && *o == pin!("Optional") => true,
    _ => return None,
  };
  match d.get_expansion() {
    Some(ExpansionBody::Tokens(body))
      if body_vocabulary_is_defined(body.unlist_ref(), &s!("\\{name}")) =>
    {
      Some((takes_opt, defined_stores(body.unlist_ref())))
    },
    _ => None,
  }
}

/// The class's in-body call of a frontmatter command (65a): a `\title` or `\author` the document body has sealed off
/// ([`crate::base_utilities::seal_digested_frontmatter`]: the paper's came before the first section) adds nothing to
/// the frontmatter, so the lock has no markup to keep for it, and a raw class that redefined the command
/// (`\<name>:redefined`) as one that keeps no value ([`class_command_stores`]) defines what the call does, as in
/// pdflatex: `\lx@sealed@class@run` runs the class's own definition in its place ([`sealed_class_run`]).
/// RecipeBook.cls:284-286 typesets each recipe's `\title` where it stands (recipebook/LongSample, whose later recipes'
/// titles were dropped). Without a class definition, or with one that stores what it is given (a frontmatter setter:
/// imsart.sty:1958, schooldocs.sty:70), the call is still dropped (user ruling 2026-10-09, a supplement's frontmatter:
/// cmpj/template, schooldocs-examples, 2301.10468). Not while such a call runs: a class command that calls the kernel's
/// (`\let\origtitle\title`, beamerbasetitle.sty:69-70, authoraftertitle.sty:11-23) reaches the kernel's, once.
/// OXIDIZED_DESIGN #526.
fn sealed_class_call(name: &str, opt: &Tokens, arg: &Tokens, kernel: &Tokens) -> Option<Tokens> {
  let (tag, role) = match name {
    "title" => ("ltx:title", ""),
    "author" => ("ltx:creator", "author"),
    _ => return None,
  };
  // the kernel's own command reached from inside the class's run: the class keeps its value through the kernel
  if lookup_bool("lx_sealed_class_call") {
    AssignValue!("lx_sealed_class_call_reached_kernel" => true, Some(Scope::Global));
    return None;
  }
  if !lookup_bool(&s!("\\{name}:redefined"))
    || lookup_bool("lx_replaying_class_setter")
    || !frontmatter_entry_sealed(tag, role)
  {
    return None;
  }
  dropped_class_setter(name)?;
  // A class command that stores what it is given is the class's frontmatter setter: run in place, kept when it prints
  // and dropped whole when it does not (`sealed_storing_run`).
  let stores = class_command_stores(name);
  let run = T_CS!(if stores {
    "\\lx@sealed@storing@run"
  } else {
    "\\lx@sealed@class@run"
  });
  let mut call = class_run_call(run, name, opt, arg);
  if stores {
    call.extend(kernel.unlist_ref().iter().copied());
  }
  Some(Tokens::new(call))
}

/// The call `run{<name>}{<opt>}{<arg>}` of a primitive that runs the class's own `\<name>`.
fn class_run_call(run: Token, name: &str, opt: &Tokens, arg: &Tokens) -> Vec<Token> {
  let name = mouth::tokenize(TeXString::assembled(name.to_string()));
  let mut call = vec![run];
  for argument in [&name, opt, arg] {
    call.push(T_BEGIN!());
    call.extend(argument.unlist_ref().iter().copied());
    call.push(T_END!());
  }
  call
}

/// [`sealed_class_call`]'s run of a class command that stores what it is given (`class_command_stores`), before the
/// kernel's part, which the seal keeps out of the frontmatter. A class `\author`/`\title` that also prints where it
/// stands — a collection's per-contribution `\author` (`\gdef\@author{#1}…\par\noindent\textit{#1}\par`, its own
/// `\maketitle` leaving `\author` defined) — shows text pdflatex shows (silent-loss #8): it runs in place and its
/// output is kept, as the in-place supplement abstract is, while the stores the frontmatter owns — the kernel's fields
/// and the raw class's stores K11 hands to the frontmatter (frontmatter_stores.rs `frontmatter_owned_stores`) — are
/// put back as they were, so the call does not replace the placed frontmatter (user ruling 2026-10-09: a supplement's
/// frontmatter does not replace the paper's; printing its text in place is right). Its other assignments stay, as in
/// pdflatex. One that prints nothing is the class's frontmatter setter, a supplement's (imsart.sty:1958,
/// schooldocs.sty:70; `perfect_kernel_batch65a`): run journaled and undone whole (`AssignmentJournalGuard::rollback`),
/// its diagnostics discarded. When no journal can open (one is already open), a run that prints is kept as above and
/// one that prints nothing keeps its other assignments, said in an Info, the frontmatter's stores put back too. A store
/// that was undefined is put back undefined. The kernel's part that follows does not
/// replay the class's command a second time (`lx_sealed_class_ran`). OXIDIZED_DESIGN_DIVERGENCES #526.
fn sealed_storing_run(name: &str, opt: Tokens, arg: Tokens) -> Result<Vec<Digested>> {
  let owned = crate::frontmatter_stores::frontmatter_owned_stores();
  let saved: Vec<Option<Stored>> = owned.iter().map(lookup_meaning).collect();
  let journal = begin_assignment_journal();
  let hold = util::logger::DiagnosticsHold::begin();
  let start = TitleRunStart::take();
  let run = run_dropped_class_command(name, &opt, &arg);
  let ran_away = start.ran_away(run.is_err())?;
  let printed = !ran_away && matches!(&run, Ok(Some(digested)) if typesets_content(digested));
  // The frontmatter's own stores as they were — a store that was undefined is undefined again, as `\@ifundefined` then
  // reads it.
  let put_back = |saved: Vec<Option<Stored>>| {
    for (cs, meaning) in owned.iter().zip(saved) {
      if !same_meaning(lookup_meaning(cs).as_ref(), meaning.as_ref()) {
        assign_meaning(cs, meaning.unwrap_or(Stored::None), Some(Scope::Global));
      }
    }
  };
  if !printed {
    // An error of the run itself propagates with its diagnostics: a Fatal stays Fatal, its record and the status with
    // it (discarding the hold would restore the report's counts too). Not a runaway limit, the run's own
    // (`TitleRunStart`).
    if run.is_err() && !ran_away {
      hold.commit();
      return run.map(|_| Vec::new());
    }
    let journaled = journal.is_some();
    let undone = journal.is_some_and(|journal| journal.rollback());
    if undone || ran_away {
      hold.discard();
    } else {
      hold.commit();
    }
    if !undone {
      // (not undone: its other assignments stay, but not over the paper's frontmatter)
      put_back(saved);
    }
    if ran_away {
      Info!(
        "frontmatter",
        "sealed",
        s!("\\{name} after the document body began is dropped: the class's own \\{name} ran away")
      );
    } else if undone {
      Info!(
        "frontmatter",
        "sealed",
        s!(
          "\\{name} after the document body began is dropped: the class's own \\{name} only stores it (a frontmatter setter, a supplement's)"
        )
      );
    } else {
      Info!(
        "frontmatter",
        "sealed",
        s!(
          "\\{name} after the document body began prints nothing: the class's own \\{name} ran{}",
          if journaled {
            " and could not be undone (its groups changed)"
          } else {
            ", its assignments kept (no journal could open)"
          }
        )
      );
    }
    return Ok(Vec::new());
  }
  if let Some(journal) = journal {
    journal.keep();
  }
  hold.commit();
  let digested = run?;
  put_back(saved);
  assign_value(
    "lx_sealed_class_ran",
    Stored::String(pin(name)),
    Some(Scope::Global),
  );
  Info!(
    "frontmatter",
    "sealed",
    s!(
      "\\{name} after the document body began runs the class's own \\{name} in place: its text stays there, the frontmatter keeps the paper's"
    )
  );
  Ok(digested.into_iter().collect())
}

/// [`sealed_class_call`]'s run: the class's `\lx@dropped@<name>[opt]{arg}`, digested where the call stands, its output
/// kept. An `\author` whose class call sets nothing in the flow — RecipeBook.cls:300-302 hands it to fancyhdr's
/// `\lfoot`, page furniture LaTeXML drops (fancyhdr.sty.ltxml:68) — is the author of the sectional unit it stands in
/// (user ruling 2026-10-11): an `ltx:creator` of that unit (`\lx@unit@creator`, LaTeXML-structure.rnc:666
/// `SectionalFrontMatter.class`), the call's optional argument, or the class's default for it (RecipeBook's
/// `O{Author: }`), as its label. OXIDIZED_DESIGN #526, #527.
fn sealed_class_run(name: &str, opt: Tokens, arg: Tokens) -> Result<Vec<Digested>> {
  let Some(digested) = run_dropped_class_command(name, &opt, &arg)? else {
    return Ok(Vec::new());
  };
  let in_flow = typesets_content(&digested);
  // A class command that reached the kernel's (through a helper the one-level look did not follow, `\@author@line`
  // calling a saved `\origauthor`) handed the author to the frontmatter, which the seal dropped: a store, not page
  // furniture.
  let reached_kernel = lookup_bool("lx_sealed_class_call_reached_kernel");
  let mut out = vec![digested];
  if name == "author" && !in_flow && !reached_kernel && hands_author_to_page_furniture(name) {
    Info!(
      "frontmatter",
      "sealed",
      "\\author after the document body began sets nothing in the flow: the author of its sectional unit"
    );
    let label = if opt.is_empty() {
      dropped_optional_default(name).unwrap_or_default()
    } else {
      opt
    };
    let mut creator = vec![T_CS!("\\lx@unit@creator"), T_BEGIN!()];
    creator.extend(label.unlist());
    creator.push(T_END!());
    creator.push(T_BEGIN!());
    creator.extend(arg.unlist());
    creator.push(T_END!());
    out.push(digest(Tokens::new(creator))?);
  } else if in_flow {
    Info!(
      "frontmatter",
      "sealed",
      s!("\\{name} after the document body began runs the class's own \\{name} in place")
    );
  } else if reached_kernel {
    Info!(
      "frontmatter",
      "sealed",
      s!(
        "\\{name} after the document body began is dropped: the class's own \\{name} hands it to the kernel's \\{name}, a store"
      )
    );
  } else {
    Info!(
      "frontmatter",
      "sealed",
      s!(
        "\\{name} after the document body began is dropped: the class's own \\{name} shows nothing and hands it to no page furniture"
      )
    );
  }
  Ok(out)
}

/// The call `cs[opt]{arg}`, without an empty `opt`.
fn setter_call(cs: Token, opt: &Tokens, arg: &Tokens) -> Tokens {
  let mut call = vec![cs];
  if !opt.is_empty() {
    call.push(T_OTHER!("["));
    call.extend(opt.unlist_ref().iter().copied());
    call.push(T_OTHER!("]"));
  }
  call.push(T_BEGIN!());
  call.extend(arg.unlist_ref().iter().copied());
  call.push(T_END!());
  Tokens::new(call)
}

/// The class's own refused `\<name>` (`\lx@dropped@<name>[opt]{arg}`), digested where the call stands, its output
/// kept; `None` without a class definition a call can be handed to ([`dropped_class_setter`]). While it runs, a call of
/// the kernel's command (a saved `\let\origtitle\title`) reaches the kernel's and is recorded
/// (`lx_sealed_class_call_reached_kernel`).
fn run_dropped_class_command(name: &str, opt: &Tokens, arg: &Tokens) -> Result<Option<Digested>> {
  let Some((takes_opt, _)) = dropped_class_setter(name) else {
    return Ok(None);
  };
  let opt = if takes_opt {
    opt.clone()
  } else {
    Tokens::default()
  };
  let call = setter_call(T_CS!(s!("\\lx@dropped@{name}")), &opt, arg);
  AssignValue!("lx_sealed_class_call" => true, Some(Scope::Global));
  AssignValue!("lx_sealed_class_call_reached_kernel" => false, Some(Scope::Global));
  let digested = digest(call);
  AssignValue!("lx_sealed_class_call" => false, Some(Scope::Global));
  Ok(Some(digested?))
}

/// On a cover, `\title` and `\author` go through `\lx@cover@<name>`, which decides at the call ([`cover_setter`]), so a
/// definition made inside the cover is met too. The setter, the kernel's or a binding's, waits as
/// `\lx@cover@kernel@<name>`; `\<name>` is a value (`SpecialCall::YieldsCalls`, OXIDIZED_DESIGN #500) handing its calls
/// over, so one the document gives it (`\def\title{X}`, 2609.21998) stands or takes its place as anywhere. #629.
fn route_cover_setters() -> Result<()> {
  // (the meaning itself, no `\let`: a copy of a setter stands for it as it was, `setter_as_copied`)
  let set = |to: &Token, from: &Token, scope| {
    assign_meaning(
      to,
      lookup_meaning(from).unwrap_or(Stored::None),
      Some(scope),
    );
  };
  for name in ["title", "author"] {
    let setter = T_CS!(s!("\\{name}"));
    let handler = locked_binding_token(&setter);
    let stands = matches!(lookup_meaning(&setter), Some(Stored::Expandable(d)) if d.yields_calls());
    if !stands {
      set(&handler, &setter, Scope::Global);
      let mut value = with_origin(DefinitionOrigin::Pool, || {
        Expandable::new(setter, None, Some(handler.into()), None)
      })?;
      value.special_call = SpecialCall::YieldsCalls;
      assign_meaning(
        &setter,
        Stored::Expandable(Rc::new(value)),
        Some(Scope::Local),
      );
    }
    // (global: the kernel's part may run after the cover, `\def\author#1{#1\end{titlepage}}`; each cover sets it anew)
    set(
      &T_CS!(s!("\\lx@cover@kernel@{name}")),
      &handler,
      Scope::Global,
    );
    set(&handler, &T_CS!(s!("\\lx@cover@{name}")), Scope::Local);
  }
  Ok(())
}

/// What a cover's call of `\<name>` runs ([`route_cover_setters`]): the definition the lock refused, where it can take
/// the call ([`dropped_class_setter`]: cernart.cls:217, 0904.2708; gr-qc9404034; glas.sty, 1006.5322), else the setter.
/// Not while a class command runs, nor for a field the document body sealed off (`sealed_class_call`, a supplement's).
fn cover_setter(name: &str) -> Token {
  let (tag, role) = if name == "title" {
    ("ltx:title", "")
  } else {
    ("ltx:creator", "author")
  };
  let own = lookup_bool(&s!("\\{name}:redefined"))
    && !lookup_bool("lx_sealed_class_call")
    && !lookup_bool("lx_replaying_class_setter")
    && !frontmatter_entry_sealed(tag, role)
    && dropped_class_setter(name).is_some();
  let part = if own { "class" } else { "kernel" };
  T_CS!(s!("\\lx@cover@{part}@{name}"))
}

/// A cover's call of the class's own `\title` or `\author` ([`cover_setter`]): it runs at the call and prints there
/// ([`titlepage_class_run`]), as in TeX; the kernel's keeps the field as metadata, which the HTML hides beside a cover
/// (LaTeXML-structure-xhtml.xsl, the `ltx:title` template; Perl's :358-359).
fn titlepage_class_call(name: &str, opt: Option<Tokens>, arg: Tokens) -> Result<Tokens> {
  let opt = opt.unwrap_or_default();
  let kernel = setter_call(T_CS!(s!("\\lx@cover@kernel@{name}")), &opt, &arg);
  let mut call = class_run_call(T_CS!("\\lx@titlepage@class@run"), name, &opt, &arg);
  call.extend(kernel.unlist());
  Ok(Tokens::new(call))
}

/// What a print on a cover ([`cover_print`]) reads otherwise: the field's `\label` and `\index` entries are the
/// metadata copy's (review probe p5: a second `\label` named `<ltx:document>`), a note's `\label` names the note, and a
/// `\thanks` sets its note where TeX sets its mark.
const COVER_PRINT_MEANINGS: [(&str, &str); 3] = [
  ("\\thanks", "\\footnote"),
  ("\\label", "\\lx@cover@label"),
  ("\\index", "\\@gobble"),
];

/// `run`, digested as a print on the cover ([`COVER_PRINT_MEANINGS`]), its notes live; a saved copy of the kernel's
/// setter it calls (`\let\oldauthor\author`) adds nothing, the metadata being the kernel's part's. The meanings are
/// masked where they are bound, as the print may leave a group open (`\def\title#1{\begin{center}#1}`) or close one.
fn cover_print<T>(run: impl FnOnce() -> Result<T>) -> Result<T> {
  let mut masks = Vec::new();
  for (cs, to) in COVER_PRINT_MEANINGS {
    masks.push((T_CS!(cs), lookup_meaning(&T_CS!(to))));
  }
  for cs in FRONTMATTER_ENTRY_POINTS {
    masks.push((T_CS!(cs), inert_copy(&T_CS!(cs))?));
  }
  let masked: Vec<_> = masks
    .into_iter()
    .filter_map(|(cs, mask)| MaskedMeaning::over(&cs, mask?))
    .collect();
  let out = run();
  masked.into_iter().for_each(MaskedMeaning::unmask);
  out
}

/// A print on the cover between the cover marks, which `settle_cover_title_ink` reads at the end of the document.
fn between_cover_marks(printed: Digested) -> Result<Vec<Digested>> {
  let begin = digest(Tokens!(T_CS!("\\lx@cover@title@begin")))?;
  let end = digest(Tokens!(T_CS!("\\lx@cover@title@end")))?;
  Ok(vec![begin, printed, end])
}

/// [`titlepage_class_call`]'s run: the class's own `\<name>`, printed on the cover where the call stands, between the
/// cover marks. One that typesets nothing (a frontmatter setter: dp_delphi.cls `\def\title#1{\xdef\@title{\@title \par
/// #1}}`, hep-ex0404013) is undone, its assignments (`AssignmentJournalGuard::rollback`) and diagnostics with it, and
/// keeps its value through the kernel's part, as outside a titlepage. One that stores and prints (review probe p2;
/// cernphprep.cls:285: 1205.3963, 2112.00610) keeps both, as in pdflatex. When no journal can open (one is already
/// open), a command that may store ([`class_command_stores`]) is not run, since it could not be undone.
fn titlepage_class_run(name: &str, opt: Tokens, arg: Tokens) -> Result<Vec<Digested>> {
  let journal = begin_assignment_journal();
  if journal.is_none() && class_command_stores(name) {
    return Ok(Vec::new());
  }
  let hold = util::logger::DiagnosticsHold::begin();
  let start = TitleRunStart::take();
  let run = cover_print(|| run_dropped_class_command(name, &opt, &arg));
  let ran_away = start.ran_away(run.is_err())?;
  if ran_away {
    let undone = journal.is_some_and(|journal| journal.rollback());
    hold.discard();
    Info!(
      "frontmatter",
      "titlepage",
      s!(
        "\\{name} inside {{titlepage}} prints nothing: the class's own \\{name} ran away{}",
        if undone { "" } else { ", its assignments kept" }
      )
    );
    return Ok(Vec::new());
  }
  let digested = match run {
    Ok(Some(digested)) => digested,
    other => {
      hold.commit();
      if let Some(journal) = journal {
        journal.keep();
      }
      return other.map(|_| Vec::new());
    },
  };
  if !typesets_content(&digested) {
    if journal.is_some_and(|journal| journal.rollback()) {
      hold.discard();
    } else {
      hold.commit();
    }
    return Ok(Vec::new());
  }
  if let Some(journal) = journal {
    note_printed_counts(&journal, name == "title");
    journal.keep();
  }
  hold.commit();
  // The class's command ran here and stays run: the kernel's part that follows does not replay it a second time
  // (`replay_dropped_class_code`; a counter it steps would count twice, int26 review p10).
  assign_value(
    "lx_sealed_class_ran",
    Stored::String(pin(name)),
    Some(Scope::Global),
  );
  Info!(
    "frontmatter",
    "titlepage",
    s!(
      "\\{name} inside {{titlepage}} runs the class's own \\{name} there, which prints it on the cover; the kernel keeps it as the document's metadata"
    )
  );
  between_cover_marks(digested)
}

/// The default of the optional argument of the class's own `\<name>` (`\lx@dropped@<name>`): a `\newcommand`'s
/// `[default]`, or an xparse command's `O{default}` (its wrapper's argument specification, RecipeBook.cls:300
/// `\RenewDocumentCommand{\author}{O{Author: } m}`).
fn dropped_optional_default(name: &str) -> Option<Tokens> {
  let Some(Stored::Expandable(d)) = lookup_meaning(&T_CS!(s!("\\lx@dropped@{name}"))) else {
    return None;
  };
  if let Some(first) = d
    .get_parameters()
    .and_then(|p| p.get_parameters().first().cloned())
  {
    return (first.name == pin!("Optional"))
      .then(|| first.extra.first().cloned())
      .flatten();
  }
  // `\__cmd_start:nNNnnn {<spec>}…`: a leading `O{<default>}` in the specification
  let Some(ExpansionBody::Tokens(body)) = d.get_expansion() else {
    return None;
  };
  let body = body.unlist_ref();
  let open = body
    .iter()
    .position(|t| t.get_catcode() == Catcode::BEGIN)?;
  let spec = &body[open + 1..];
  let first = spec.iter().find(|t| t.get_catcode() != Catcode::SPACE)?;
  if !(first.with_str(|s| s == "O")
    && spec
      .get(1)
      .is_some_and(|t| t.get_catcode() == Catcode::BEGIN))
  {
    return None;
  }
  let mut depth = 0usize;
  let mut default = Vec::new();
  for t in &spec[2..] {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END if depth == 0 => return Some(Tokens::new(default)),
      Catcode::END => depth -= 1,
      _ => {},
    }
    default.push(*t);
  }
  None
}

/// Whether the class's own `\<name>` (`\lx@dropped@<name>`) may keep a value — a frontmatter setter, whose later call
/// is a supplement's, dropped as the base drops it — rather than only typesetting or setting page furniture. Fail-safe:
/// a body is free of stores only on positive evidence ([`body_keeps_a_value`]), since a late author made the author of
/// a section where pdflatex prints nothing would invent content. imsart.sty:1958-1968 `\xdef\@title{#1}`; a token
/// register filled in any form (`\authtoks\expandafter{\the\authtoks #1}`), a box filled and not printed
/// (`\setbox\authbox\vbox{\unvbox\authbox\hbox{#1}}`) likewise.
fn class_command_stores(name: &str) -> bool {
  let Some(Stored::Expandable(d)) = lookup_meaning(&T_CS!(s!("\\lx@dropped@{name}"))) else {
    return false;
  };
  let Some(ExpansionBody::Tokens(body)) = d.get_expansion() else {
    return false;
  };
  // (the command's own name in its body, or the robust `\<name>\ ` beside it, is an xparse wrapper's handle for its
  // messages, `\__cmd_start:nNNnnn`'s `N`s, not code the class wrote)
  body_keeps_a_value(body.unlist_ref(), Some(&T_CS!(s!("\\{name}"))))
}

/// The page furniture a class sets instead of the flow: fancyhdr.sty:144-149 (`\fancyhead`, `\fancyfoot`,
/// `\fancyhf` and their offsets) and :270-281 (`\lhead` … `\rfoot`); latex.ltx's marks (`\markboth`, `\markright`,
/// `\@mkboth`) and the page style's heads and feet (`\@oddhead`, `\@evenhead`, `\@oddfoot`, `\@evenfoot`,
/// latex.ltx:18305-18312 `\ps@empty`/`\ps@plain`). A call of one, or a definition of one, keeps no frontmatter value.
const PAGE_FURNITURE: &[&str] = &[
  "\\lhead",
  "\\chead",
  "\\rhead",
  "\\lfoot",
  "\\cfoot",
  "\\rfoot",
  "\\fancyhead",
  "\\fancyfoot",
  "\\fancyhf",
  "\\fancyheadoffset",
  "\\fancyfootoffset",
  "\\fancyhfoffset",
  "\\markboth",
  "\\markright",
  "\\@mkboth",
  "\\@oddhead",
  "\\@evenhead",
  "\\@oddfoot",
  "\\@evenfoot",
];

/// The dispatchers whose own bodies are the kernel's mechanism, not the class's: their targets are followed instead.
const DISPATCHERS: &[&str] = &[
  "\\@ifnextchar",
  "\\kernel@ifnextchar",
  "\\@ifstar",
  "\\@dblarg",
  "\\@testopt",
  "\\@protected@testopt",
  "\\@ifundefined",
  "\\protect",
];

/// The LaTeX kernel's expl3 modules (`\__cmd_start:nNNnnn`, `\tl_set:Nn`, `\prg_do_nothing:`): their functions are the
/// kernel's mechanism, not followed. A class's own expl3 functions (`\my_store_author:n`, made with `\cs_new:Npn`) are.
const KERNEL_EXPL3_MODULES: &[&str] = &[
  "cmd", "prg", "tl", "cs", "exp", "use", "seq", "clist", "prop", "int", "bool", "str", "token",
  "peek", "keys", "msg", "iow", "ior", "file", "box", "coffin", "fp", "dim", "skip", "muskip",
  "regex", "char", "quark", "scan", "sys", "kernel", "hook", "color", "draw", "pdf", "sort",
  "text", "intarray", "flag", "legacy", "mode", "if", "group", "c", "l", "g", "q", "s",
];

/// The body of the macro `t`, called from a class command's body (`itself`: the command, not followed), that the store
/// check ([`body_keeps_a_value`]) looks into, and whether that look is free: an xparse command's `\<name> code` (its
/// wrapper hands the arguments over: the class's real body, RecipeBook.cls:300) costs no level. Not followed: the
/// kernel's dispatchers and expl3 functions, and the command's own name or robust `\<name>\ `. (The unit-author check
/// follows nothing: [`hands_author_to_page_furniture`].)
fn followed_body(t: &Token, itself: &Token) -> Option<(Tokens, bool)> {
  if t.get_catcode() != Catcode::CS {
    return None;
  }
  let (skip, free) = t.with_cs_name(|n| {
    let module = n
      .trim_start_matches('\\')
      .trim_start_matches("__")
      .split(['_', ':'])
      .next()
      .unwrap_or("");
    let kernel_expl3 =
      n.contains(':') && !n.ends_with(" code") && KERNEL_EXPL3_MODULES.contains(&module);
    let own_name = itself.with_cs_name(|m| n.trim_end() == m);
    (
      DISPATCHERS.contains(&n) || kernel_expl3 || own_name,
      n.ends_with(" code"),
    )
  });
  if skip {
    return None;
  }
  match lookup_meaning(t) {
    Some(Stored::Expandable(callee)) => match callee.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some((body.clone(), free)),
      _ => None,
    },
    _ => None,
  }
}

/// Whether the class's own `\<name>` body hands the AUTHOR straight to page furniture (OXIDIZED_DESIGN #527, user
/// ruling 2026-10-11): the macro's own expansion — or, for an xparse command, its `\<name> code` macro, where the
/// arguments arrive (RecipeBook.cls:300 `\RenewDocumentCommand{\author}{O{Author: } m}{\lfoot{#1#2}}`) — directly
/// holds a call of [`PAGE_FURNITURE`] (`\lfoot{…}`, `\fancyhead[RO]{…}`, `\markboth{…}{…}`) or a definition of it
/// (`\def\@oddfoot{…}`), run by the body itself (top brace level, outside any conditional), whose argument holds the
/// author's own parameter (`#1` of `[1]`, `#2` of `[2][]`; for xparse, the last `m` of the specification,
/// [`xparse_author_parameter`]), alone or beside other text (`{#1 et al.}`). No helper and no dispatcher is followed:
/// a body that reads its own arguments (`\@ifnextchar[…`, `\@ifstar`), or hands the author to a macro of its own
/// (`\@runhead{#1}`, an expl3 `\my_mark:n{#1}`), is dropped — the fail-safe residual, recorded in #527. The positive
/// evidence a late `\author` that shows nothing in the flow and stores nothing needs to become its unit's author.
fn hands_author_to_page_furniture(name: &str) -> bool {
  let Some(Stored::Expandable(d)) = lookup_meaning(&T_CS!(s!("\\lx@dropped@{name}"))) else {
    return false;
  };
  let Some(ExpansionBody::Tokens(body)) = d.get_expansion() else {
    return false;
  };
  let (own, author) = if let Some(author) = author_parameter(&d) {
    (d.clone(), author)
  } else {
    // an xparse command's wrapper reads no parameters; its `\<name> code` takes them, numbered as the wrapper's
    // argument specification lists them
    let Some(code) = body.unlist_ref().iter().find_map(|t| {
      match t.get_catcode() == Catcode::CS && t.with_cs_name(|n| n.ends_with(" code")) {
        true => match lookup_meaning(t) {
          Some(Stored::Expandable(code)) => Some(code),
          _ => None,
        },
        false => None,
      }
    }) else {
      return false;
    };
    // (a specification of `m`s only is optimized away, ltcmd.dtx `\__cmd_start_optimized:`: the code macro's
    // parameters are the arguments, all mandatory)
    let optimized = body.unlist_ref().iter().any(|t| {
      t.get_catcode() == Catcode::CS && t.with_cs_name(|n| n == "\\__cmd_start_optimized:")
    });
    let author = if optimized {
      author_parameter(&code)
    } else {
      xparse_author_parameter(body.unlist_ref())
    };
    let Some(author) = author else {
      return false;
    };
    (code, author)
  };
  let Some(ExpansionBody::Tokens(own_body)) = own.get_expansion() else {
    return false;
  };
  furniture_takes_the_author(own_body.unlist_ref(), author)
}

/// The position of the author in an xparse command's argument specification (its wrapper's first brace group,
/// `\__cmd_start:nNNnnn {O{Author: } m}…`): the last `m`, counting `m`, `o` and `O{…}` (a `+` prefix skipped). `None`
/// for a specification with any other kind (`d`, `D`, `s`, `t`, `e`, `E`, `r`, `R`, `v`, `>{…}`) or without an `m`:
/// fail-safe, no unit author. `{m O{Anon}}{\lfoot{#2}}` puts the optional in the foot, not the author.
fn xparse_author_parameter(wrapper: &[Token]) -> Option<usize> {
  let open = wrapper
    .iter()
    .position(|t| t.get_catcode() == Catcode::BEGIN)?;
  let spec = &wrapper[open + 1..];
  let mut position = 0usize;
  let mut author = None;
  let mut i = 0usize;
  while let Some(t) = spec.get(i) {
    match t.get_catcode() {
      Catcode::END => return author,
      Catcode::SPACE => {},
      _ => match t.with_str(|s| s.to_string()).as_str() {
        "+" => {},
        "m" => {
          position += 1;
          author = Some(position);
        },
        "o" => position += 1,
        "O" => {
          position += 1;
          // its default, a brace group
          if spec
            .get(i + 1)
            .is_some_and(|n| n.get_catcode() == Catcode::BEGIN)
          {
            let mut depth = 0usize;
            for (j, n) in spec.iter().enumerate().skip(i + 1) {
              match n.get_catcode() {
                Catcode::BEGIN => depth += 1,
                Catcode::END => {
                  depth = depth.saturating_sub(1);
                  if depth == 0 {
                    i = j;
                    break;
                  }
                },
                _ => {},
              }
            }
          }
        },
        _ => return None,
      },
    }
    i += 1;
  }
  None
}

/// The number of a macro's author parameter: its last mandatory value-carrying one; `None` for a macro without one.
/// (Defensive: a delimited `\def\author[#1]#2` is never run — `dropped_class_setter`'s shape gate refuses it, so the
/// late author is dropped, as the base drops it — but its literal `[`/`]` matches carry no value and take no number.)
fn author_parameter(d: &Expandable) -> Option<usize> {
  let parameters = d.get_parameters()?.get_parameters();
  let values: Vec<_> = parameters.iter().filter(|p| !p.novalue).collect();
  values
    .iter()
    .rposition(|p| p.name != pin!("Optional"))
    .map(|i| i + 1)
}

/// [`hands_author_to_page_furniture`] over the command's own body, `author` the number of its author parameter.
fn furniture_takes_the_author(body: &[Token], author: usize) -> bool {
  let is_cs = |t: &Token| t.get_catcode() == Catcode::CS;
  let named = |t: &Token, set: &[&str]| is_cs(t) && t.with_cs_name(|n| set.contains(&n));
  // the end of the brace group opening at or after `from`
  let group_end = |from: usize| -> Option<(usize, usize)> {
    let open = body[from..]
      .iter()
      .position(|n| n.get_catcode() == Catcode::BEGIN)?
      + from;
    let mut depth = 0usize;
    for (j, n) in body.iter().enumerate().skip(open) {
      match n.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => {
          depth = depth.saturating_sub(1);
          if depth == 0 {
            return Some((open, j));
          }
        },
        _ => {},
      }
    }
    None
  };
  let author = author.to_string();
  let holds_author = |span: &[Token]| {
    span
      .iter()
      .any(|n| n.get_catcode() == Catcode::ARG && n.with_str(|s| s == author))
  };
  // Only furniture the body itself runs counts: at its top brace level (not inside another macro's argument,
  // `\@gobble{\lfoot{#1}}`) and outside any conditional (`\if@authfoot\lfoot{#1}\fi`, `\iffalse…\fi`; a
  // conditional known by its meaning, a `\newif` flag included). Fail-safe: an empty-check
  // `\ifx\relax#1\relax\else\lfoot{#1}\fi` is dropped too, as the base drops it.
  // A group `\begingroup…\endgroup`/`\bgroup…\egroup` (known by meaning, as a `\let` alias) counts as a brace level: a
  // local furniture setting there is discarded at its end (fancyhdr.sty:34, :50-51 `\lfoot` is local). `\unless` is a
  // prefix of the conditional it negates, not one of its own.
  let begingroup = lookup_meaning(&T_CS!("\\begingroup"));
  let endgroup = lookup_meaning(&T_CS!("\\endgroup"));
  let group_change = |t: &Token| -> i32 {
    match lookup_meaning(t) {
      Some(Stored::Token(ref x)) if x.get_catcode() == Catcode::BEGIN => 1,
      Some(Stored::Token(ref x)) if x.get_catcode() == Catcode::END => -1,
      m if m.is_some() && same_meaning(m.as_ref(), begingroup.as_ref()) => 1,
      m if m.is_some() && same_meaning(m.as_ref(), endgroup.as_ref()) => -1,
      _ => 0,
    }
  };
  let ends_conditional = |t: &Token| t.with_cs_name(|n| n == "\\fi");
  let inside_conditional = |t: &Token| t.with_cs_name(|n| n == "\\else" || n == "\\or");
  let opens_conditional = |t: &Token| {
    !ends_conditional(t)
      && !inside_conditional(t)
      && !t.with_cs_name(|n| n == "\\unless")
      && lookup_conditional(t).is_some()
  };
  // A `\fi`, `\else` or `\or` with no conditional known to be open closes one opened by something not recognised
  // (`\def\ifauthfoot{\iffalse}` then `\ifauthfoot\lfoot{#1}\fi`): no unit author can be read from the body.
  let mut depth = 0usize;
  for t in body.iter().filter(|t| t.get_catcode() == Catcode::CS) {
    if ends_conditional(t) || inside_conditional(t) {
      if depth == 0 {
        return false;
      }
      if ends_conditional(t) {
        depth -= 1;
      }
    } else if opens_conditional(t) {
      depth += 1;
    }
  }
  let mut braces = 0usize;
  let mut conditionals = 0usize;
  for (i, t) in body.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => braces += 1,
      Catcode::END => braces = braces.saturating_sub(1),
      Catcode::CS => {
        if ends_conditional(t) {
          conditionals = conditionals.saturating_sub(1);
        } else if opens_conditional(t) {
          conditionals += 1;
        } else {
          match group_change(t) {
            1 => braces += 1,
            -1 => braces = braces.saturating_sub(1),
            _ => {},
          }
        }
      },
      _ => {},
    }
    if braces > 0 || conditionals > 0 {
      continue;
    }
    if named(t, PAGE_FURNITURE) {
      // a call: its optional `[…]` and up to two brace groups (`\markboth{…}{…}`)
      let mut at = i + 1;
      let mut groups = 0;
      while let Some(n) = body.get(at) {
        if n.get_catcode() == Catcode::SPACE {
          at += 1;
        } else if n.get_catcode() == Catcode::OTHER && n.with_str(|s| s == "[") {
          at += body[at..]
            .iter()
            .position(|c| c.with_str(|s| s == "]"))
            .unwrap_or(body.len() - at)
            + 1;
        } else if n.get_catcode() == Catcode::BEGIN && groups < 2 {
          let Some((open, close)) = group_end(at) else {
            break;
          };
          if holds_author(&body[open..=close]) {
            return true;
          }
          groups += 1;
          at = close + 1;
        } else {
          break;
        }
      }
    } else if named(t, BODY_DEFINERS_FOR_FURNITURE)
      && let Some(target) = body[i + 1..]
        .iter()
        .position(|n| is_cs(n) && !named(n, BODY_DEFINERS_FOR_FURNITURE))
      && named(&body[i + 1 + target], PAGE_FURNITURE)
      && let Some((open, close)) = group_end(i + 2 + target)
      && holds_author(&body[open..=close])
    {
      return true;
    }
  }
  false
}

/// The definers a page-furniture definition is made with (`\def\@oddfoot{#1}`, `\global\def…`, `\renewcommand{…}`).
const BODY_DEFINERS_FOR_FURNITURE: &[&str] = &[
  "\\def",
  "\\gdef",
  "\\edef",
  "\\xdef",
  "\\global",
  "\\long",
  "\\protected",
  "\\renewcommand",
  "\\newcommand",
  "\\providecommand",
];

/// [`class_command_stores`] over one body; `follow` (the command itself, not followed) for the one level of macros it
/// calls. A store is any assignment: a definer (`\def` `\gdef` `\edef` `\xdef` `\let` `\futurelet` `\protected@edef`
/// `\protected@xdef` `\global` `\g@addto@macro` `\addto@hook` `\appto` `\gappto` `\csdef` `\csgdef` `\cslet`
/// `\renewcommand` `\newcommand` `\providecommand` `\DeclareRobustCommand` `\advance` `\multiply` `\divide`
/// `\chardef` `\countdef` `\toksdef` `\setlength` `\addtolength` `\setcounter` `\addtocounter` `\stepcounter`, the
/// expl3 `…_set`/`_put`/`_add`/`_incr`/`_concat`/`_clear` families), or a token register named other than after a reader
/// (`\the`, `\showthe`, `\number`, `\romannumeral`, `\showtokens`, a box printer): tex.web §1226 reads a token
/// register's right-hand side with `get_x_token`, so `\authtoks\expandafter{…}`, `\expandafter\authtoks\expandafter{…}`
/// and `\authtoks\othertoks` all assign it. Not stores: a definition of page furniture ([`PAGE_FURNITURE`]), and a box
/// filled (`\setbox`, `\sbox`, `\savebox`) when the body prints a box outside the fillers' own box specifications
/// (`\sbox\@tempboxa{…}…\usebox\@tempboxa`: typesetting; the `\unvbox` inside `\setbox\authbox\vbox{\unvbox\authbox…}`
/// appends, it does not print). Residuals, dropped as the base drops them: a scratch `\toks@{#1}` used only to typeset
/// it, and formatting `{\let\\\newline #1}` (a brace pair is most often a macro's argument, so no group is counted).
fn body_keeps_a_value(body: &[Token], follow: Option<&Token>) -> bool {
  const DEFINERS: &[&str] = &[
    "\\def",
    "\\gdef",
    "\\edef",
    "\\xdef",
    "\\let",
    "\\futurelet",
    "\\protected@edef",
    "\\protected@xdef",
    "\\global",
    "\\g@addto@macro",
    "\\addto@hook",
    "\\appto",
    "\\gappto",
    "\\csdef",
    "\\csgdef",
    "\\csedef",
    "\\csxdef",
    "\\cslet",
    "\\csletcs",
    "\\renewcommand",
    "\\newcommand",
    "\\providecommand",
    "\\DeclareRobustCommand",
    "\\advance",
    "\\multiply",
    "\\divide",
    "\\chardef",
    "\\mathchardef",
    "\\countdef",
    "\\dimendef",
    "\\skipdef",
    "\\toksdef",
    "\\setlength",
    "\\addtolength",
    "\\setcounter",
    "\\addtocounter",
    "\\stepcounter",
    "\\refstepcounter",
  ];
  const EXPL3_ASSIGNMENTS: &[&str] = &[
    "_set", "_gset", "_put", "_gput", "_add", "_gadd", "_incr", "_gincr", "_concat", "_gconcat",
    "_clear", "_gclear",
  ];
  const BOX_FILLERS: &[&str] = &["\\setbox", "\\sbox", "\\savebox"];
  const BOX_PRINTERS: &[&str] = &[
    "\\usebox",
    "\\box",
    "\\copy",
    "\\unhbox",
    "\\unvbox",
    "\\unhcopy",
    "\\unvcopy",
  ];
  const READERS: &[&str] = &[
    "\\the",
    "\\showthe",
    "\\number",
    "\\romannumeral",
    "\\showtokens",
  ];

  let is_cs = |t: &Token| t.get_catcode() == Catcode::CS;
  let named = |t: &Token, set: &[&str]| is_cs(t) && t.with_cs_name(|n| set.contains(&n));
  // each box filler's own specification: from the filler to the end of the first brace group after it
  let mut in_filler = vec![false; body.len()];
  for (i, t) in body.iter().enumerate() {
    if !named(t, BOX_FILLERS) {
      continue;
    }
    let Some(open) = body[i..]
      .iter()
      .position(|n| n.get_catcode() == Catcode::BEGIN)
      .map(|o| o + i)
    else {
      continue;
    };
    let mut depth = 0usize;
    for (j, n) in body.iter().enumerate().skip(open) {
      match n.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth = depth.saturating_sub(1),
        _ => {},
      }
      if depth == 0 {
        in_filler[i..=j].iter_mut().for_each(|f| *f = true);
        break;
      }
    }
  }
  let prints_box = body
    .iter()
    .enumerate()
    .any(|(i, t)| !in_filler[i] && named(t, BOX_PRINTERS));
  for (i, t) in body.iter().enumerate() {
    if !is_cs(t) {
      continue;
    }
    let (definer, expl3_assignment, filler, furniture) = t.with_cs_name(|n| {
      (
        DEFINERS.contains(&n),
        n.contains(':') && EXPL3_ASSIGNMENTS.iter().any(|a| n.contains(a)),
        BOX_FILLERS.contains(&n),
        PAGE_FURNITURE.contains(&n),
      )
    });
    if filler {
      if prints_box {
        continue;
      }
      return true;
    }
    if definer || expl3_assignment {
      // (what it defines: the first control sequence after it, `\def\@oddfoot`, `\renewcommand{\@oddfoot}`)
      let target = body[i + 1..]
        .iter()
        .find(|n| is_cs(n) && !named(n, DEFINERS) && !named(n, &["\\long", "\\protected"]));
      if target.is_some_and(|n| named(n, PAGE_FURNITURE)) {
        continue;
      }
      return true;
    }
    if furniture {
      continue;
    }
    let reader = body[..i]
      .iter()
      .rev()
      .find(|p| p.get_catcode() != Catcode::SPACE)
      .is_some_and(|p| named(p, READERS) || named(p, BOX_PRINTERS) || named(p, BOX_FILLERS));
    match lookup_meaning(t) {
      // a token register named other than after a reader: assigned in some form (a dimension or count used as a
      // value, `O{\recipetitlefontsize}`, is not; their assignments go through `\setlength`, `\advance` …)
      Some(Stored::Register(ref r))
        if !reader && matches!(r.register_type, RegisterType::Tokens) =>
      {
        return true;
      },
      _ => {
        if let Some(itself) = follow
          && let Some((callee, free)) = followed_body(t, itself)
          && body_keeps_a_value(callee.unlist_ref(), if free { Some(itself) } else { None })
        {
          return true;
        }
      },
    }
  }
  false
}

/// The sectional units an `\lx@unit@creator` belongs to (LaTeXML-structure.rnc: their models open with
/// `SectionalFrontMatter.class*`).
const SECTIONAL_UNITS: [&str; 9] = [
  "ltx:part",
  "ltx:chapter",
  "ltx:section",
  "ltx:subsection",
  "ltx:subsubsection",
  "ltx:paragraph",
  "ltx:subparagraph",
  "ltx:appendix",
  "ltx:slide",
];

/// Whether code ending in `tokens` may read what follows it: its final command — the last token, or the one before its
/// trailing braced groups and `\csname…\endcsname` operands, `\expandafter`s passed over — is a macro (what it reads
/// cannot be told from here: environ's `\NewEnviron` begin code `\expandafter\Collect@Body\csname env@…@parse
/// \endcsname`, wiley-article.cls:446-489, 1706.00599, defines its reader as it runs) or takes arguments. A begin code
/// that does would read the environment's body, which a replay does not have: it is not replayed (smfart.cls:552-558's
/// `\begin{@genabstract}{abstract}`, whose `\@getgenabstext#1\end #2` scans the body). One that ends in a
/// primitive taking none (frontiersFPHY.cls:523 `\par`, memo-l.cls:84 `\indent`, lipics `\ignorespaces`) is: a reader
/// inside the code reads the code's own rest (frontiersFPHY.cls:521's `\fontfamily{\sfdefault}`).
pub(crate) fn tail_reads_ahead(tokens: &[Token]) -> bool {
  let mut i = tokens.len();
  let next = |i: &mut usize| -> Option<Token> {
    while *i > 0 {
      *i -= 1;
      if tokens[*i].get_catcode() != Catcode::SPACE {
        return Some(tokens[*i]);
      }
    }
    None
  };
  let Some(mut last) = next(&mut i) else {
    return false;
  };
  // the trailing operands — braced groups, `\csname…\endcsname` runs — back to the command they follow
  loop {
    if last.get_catcode() == Catcode::END {
      let mut level = 1usize;
      while level > 0 {
        let Some(t) = next(&mut i) else {
          return false;
        };
        match t.get_catcode() {
          Catcode::END => level += 1,
          Catcode::BEGIN => level -= 1,
          _ => {},
        }
      }
    } else if last.get_catcode() == Catcode::CS && last.with_cs_name(|n| n == "\\endcsname") {
      loop {
        let Some(t) = next(&mut i) else {
          return false;
        };
        if t.get_catcode() == Catcode::CS && t.with_cs_name(|n| n == "\\csname") {
          break;
        }
      }
    } else {
      break;
    }
    let Some(t) = next(&mut i) else {
      return false;
    };
    last = t;
  }
  while last.get_catcode() == Catcode::CS && last.with_cs_name(|n| n == "\\expandafter") {
    let Some(t) = next(&mut i) else {
      return false;
    };
    last = t;
  }
  if !last.get_catcode().is_active_or_cs() {
    return false;
  }
  // a definition's target is no command the code runs: `\def\msccodes{…}` (cmmse2008.cls:146, 0806.4576) ends in
  // `\def`, which reads its operands in the code, as `\renewcommand\pickup{…}` does; nor is `\let`'s value
  // (`\let\savedpickup\pickup`, `\let\savedpickup=\pickup`)
  let is_cs = |t: &Token, names: &[&str]| {
    t.get_catcode() == Catcode::CS && t.with_cs_name(|n| names.contains(&n))
  };
  let before = next(&mut i);
  if before.is_some_and(|before| {
    is_cs(&before, &[
      "\\def",
      "\\gdef",
      "\\edef",
      "\\xdef",
      "\\newcommand",
      "\\renewcommand",
      "\\providecommand",
      "\\DeclareRobustCommand",
    ])
  }) {
    return false;
  }
  let target = match before {
    Some(before) if before.get_catcode() == Catcode::OTHER && before.to_string() == "=" => {
      next(&mut i)
    },
    before => before,
  };
  if target.is_some_and(|t| t.get_catcode().is_active_or_cs())
    && next(&mut i).is_some_and(|t| is_cs(&t, &["\\let"]))
  {
    return false;
  }
  match lookup_meaning(&last) {
    Some(Stored::Expandable(_)) => true,
    _ => lookup_definition(&last).ok().flatten().is_some_and(|d| {
      d.get_parameters()
        .is_some_and(|p| !p.get_parameters().is_empty())
    }),
  }
}

/// Whether code `tokens` calls a macro whose parameter text has a delimiter that does not occur later in the code, so
/// the call reads on past the code's end: wds10.sty:527-531's `\abstract` ends `\pickup\ignorespaces`, and `\pickup`
/// (:539 `\long\def\pickup#1\end#2`) reads the environment's body up to its `\end` (0910.4848), which a replay does
/// not have. Only the code's own calls count, the tokens outside braces: a braced group is an argument or a body
/// (`\edef\x{\expandafter\strip@prefix\meaning\relax}`). A definition's operands are no calls: the target and parameter
/// text of `\def`/`\gdef`/`\edef`/`\xdef` (`\def\pickup#1\end#2{…}` in the code), both of `\let`'s (`\let\saved\pickup`),
/// `\futurelet`'s target and the command a `\newcommand`/`\renewcommand`/`\providecommand`/`\DeclareRobustCommand`
/// defines. Nor is a call whose argument the code's expansion produces: one after `\expandafter`
/// (`\expandafter\rem@pt\the\dimen@`), or followed by `\meaning`, `\the`, `\string` or another primitive whose
/// expansion is text the code does not show (`\strip@prefix`'s `>` comes from `\meaning`).
/// The limit: a delimiter a macro of the code expands to (`\pickup\foo`, `\foo` holding `\end`) is not seen, so
/// such a code is refused, which only leaves it unreplayed, as Perl never replays a refused code.
fn delimiter_reads_ahead(tokens: &[Token]) -> bool {
  const DEFINERS: [&str; 4] = ["\\def", "\\gdef", "\\edef", "\\xdef"];
  const COMMAND_DEFINERS: [&str; 4] = [
    "\\newcommand",
    "\\renewcommand",
    "\\providecommand",
    "\\DeclareRobustCommand",
  ];
  // primitives whose expansion is text the code does not show (tex.web §468 `conv_toks`, §465 `the_toks`)
  const PRODUCERS: [&str; 10] = [
    "\\meaning",
    "\\the",
    "\\string",
    "\\detokenize",
    "\\unexpanded",
    "\\number",
    "\\romannumeral",
    "\\jobname",
    "\\fontname",
    "\\csname",
  ];
  let is_cs = |t: &Token, names: &[&str]| {
    t.get_catcode() == Catcode::CS && t.with_cs_name(|n| names.contains(&n))
  };
  let mut depth = 0usize;
  let mut i = 0;
  // the next token outside braces at or after `i`, skipping spaces
  let next_operand = |mut i: usize| {
    while tokens
      .get(i)
      .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
    {
      i += 1;
    }
    i
  };
  let mut after_expandafter = false;
  while let Some(t) = tokens.get(i) {
    let catcode = t.get_catcode();
    if catcode == Catcode::BEGIN {
      depth += 1;
    } else if catcode == Catcode::END {
      depth = depth.saturating_sub(1);
    }
    if depth > 0
      || catcode == Catcode::BEGIN
      || catcode == Catcode::END
      || catcode == Catcode::SPACE
    {
      i += 1;
      continue;
    }
    if is_cs(t, &DEFINERS) {
      // the target, then the parameter text up to the body's `{`
      i = next_operand(i + 1) + 1;
      while tokens
        .get(i)
        .is_some_and(|t| t.get_catcode() != Catcode::BEGIN)
      {
        i += 1;
      }
      after_expandafter = false;
      continue;
    }
    if is_cs(t, &["\\let"]) {
      // the target, an optional `=` and one optional space, the value
      i = next_operand(i + 1) + 1;
      i = next_operand(i);
      if tokens
        .get(i)
        .is_some_and(|t| t.get_catcode() == Catcode::OTHER && t.to_string() == "=")
      {
        i = next_operand(i + 1);
      }
      i += 1;
      after_expandafter = false;
      continue;
    }
    if is_cs(t, &["\\futurelet"]) || is_cs(t, &COMMAND_DEFINERS) {
      i = next_operand(i + 1);
      if tokens
        .get(i)
        .is_some_and(|t| t.get_catcode() == Catcode::OTHER && t.to_string() == "*")
      {
        i = next_operand(i + 1);
      }
      if tokens
        .get(i)
        .is_some_and(|t| t.get_catcode().is_active_or_cs())
      {
        i += 1;
      }
      after_expandafter = false;
      continue;
    }
    let call = t.get_catcode().is_active_or_cs() && !after_expandafter;
    after_expandafter = is_cs(t, &["\\expandafter"]);
    i += 1;
    if !call {
      continue;
    }
    let Some(Stored::Expandable(definition)) = lookup_meaning(t) else {
      continue;
    };
    let Some(parameters) = definition.get_parameters() else {
      continue;
    };
    let rest = &tokens[i..];
    if rest.iter().any(|t| is_cs(t, &PRODUCERS)) {
      continue;
    }
    if parameters.get_parameters().iter().any(|p| {
      p.name == pin!("Until")
        && p
          .extra
          .first()
          .and_then(|delimiter| delimiter.unlist_ref().first())
          .is_some_and(|first| !rest.contains(first))
    }) {
      return true;
    }
  }
  false
}

/// Whether `code` runs a macro that reads on to the next `\end`, the environment's body: itself, or through a macro it
/// calls, with no `\end` after the call there (environ.sty:55-84 `\Collect@Body` lets the environment be
/// `\Collect@@Body#1\end#2`; amsmath.sty:1412-1434 `\collect@body` alike; vc.cls:138, 2405.19056).
fn collects_the_body(code: &Tokens) -> bool {
  let end = T_CS!("\\end");
  let mut seen: rustc_hash::FxHashSet<Token> = rustc_hash::FxHashSet::default();
  let mut codes = vec![code.clone()];
  while let Some(code) = codes.pop() {
    let tokens = code.unlist_ref();
    let mut i = 0;
    while let Some(t) = tokens.get(i) {
      let past = tokens_unit_end(tokens, i);
      let group = past > i + 1;
      i = past;
      if group {
        continue;
      }
      let mut called = *t;
      if t.defined_as(&T_CS!("\\let")) {
        // it runs nothing: its source counts where the code calls the target after it, or names it by `\csname`
        let (mut target, mut at) = tokens_read_argument(tokens, i);
        if target
          .first()
          .is_some_and(|t| t.defined_as(&T_CS!("\\csname")))
        {
          target.clear();
          while tokens
            .get(at)
            .is_some_and(|t| !t.defined_as(&T_CS!("\\endcsname")))
          {
            at += 1;
          }
          at += 1;
        }
        let (mut source, mut past) = tokens_read_argument(tokens, at.min(tokens.len()));
        if source.first().is_some_and(|t| t.defined_as(&T_OTHER!("="))) {
          (source, past) = tokens_read_argument(tokens, past);
        }
        i = past;
        let Some(source) = source.first() else {
          continue;
        };
        if !target.iter().all(|t| tokens[i..].contains(t)) {
          continue;
        }
        called = *source;
      } else if t.reads_next_unexpanded()
        || t.defined_as(&T_CS!("\\newcommand"))
        || t.defined_as(&T_CS!("\\renewcommand"))
        || t.defined_as(&T_CS!("\\providecommand"))
        || t.defined_as(&T_CS!("\\DeclareRobustCommand"))
      {
        i = tokens_read_argument(tokens, i).1;
        continue;
      }
      let Ok(Some(Stored::Expandable(definition))) = lookup_definition_stored(&called) else {
        continue;
      };
      let to_end = definition.get_parameters().is_some_and(|parameters| {
        parameters.get_parameters().iter().any(|p| {
          p.name == pin!("Until")
            && p
              .extra
              .first()
              .is_some_and(|delimiter| delimiter.unlist_ref().first() == Some(&end))
        })
      });
      if to_end && !tokens[i..].contains(&end) {
        return true;
      }
      if seen.insert(called)
        && let Some(ExpansionBody::Tokens(body)) = definition.get_expansion()
      {
        codes.push(body.clone());
      }
    }
  }
  false
}

/// The box registers a dropped body `\setbox`es itself (`\global\setbox\abstractbox=\vtop\bgroup`, memo-l.cls:80), as
/// their value keys (`box<n>`), the register read as `\setbox` reads it: a store, as [`defined_stores`]'s are.
fn filled_boxes(body: &[Token]) -> Vec<String> {
  let mut boxes: Vec<String> = Vec::new();
  for (i, t) in body.iter().enumerate() {
    if t.get_catcode() != Catcode::CS || !t.with_cs_name(|n| n == "\\setbox") {
      continue;
    }
    // (a register, as `\newbox`'s `\chardef` makes: a scratch `\setbox0` or an undefined name is no store)
    let Some(target) = body.get(i + 1).filter(|t| {
      t.get_catcode() == Catcode::CS && matches!(lookup_meaning(t), Some(Stored::Register(_)))
    }) else {
      continue;
    };
    let number = reading_from_mouth(Mouth::default(), || {
      unread(Tokens!(*target));
      read_number()
    });
    if let Ok(number) = number {
      let key = s!("box{}", number.value_of());
      if !boxes.contains(&key) {
        boxes.push(key);
      }
    }
  }
  boxes
}

/// After a raw class or package loaded (frontmatter_stores.rs `\lx@class@loaded@raw`, `\lx@package@loaded@raw`): the
/// `\@author` it left, kept ([`CLASS_AUTHOR_READER`]) for the speculative run of the class's whole title page
/// ([`title_page_print_tokens`]), when it is a reader a raw file defined — a parameterless macro whose body reads a
/// control sequence a raw file, a binding or the document defined, or a token register — and the file's own `\author`
/// (refused by the lock, `\lx@dropped@author`, or its own) does not define `\@author` itself
/// (`\def\author#1{\gdef\@author{#1}}` keeps the names there, which the kernel's value is). The kernel's `\author`
/// (sect05.rs, Perl latex_constructs.pool.ltxml:1076-1079 `\def\@author{#2}`) or a binding's (authblk_sty.rs) then
/// replaces it, though it is the only code that prints the class's affiliation list: copernicus.cls:1329-1352
/// `\renewcommand\@author{\AB@names\AB@affillist}` (0712.1312, 1401.4706; authblk's since #1584), oasics.cls:628-635
/// under the authblk
/// binding (1709.00722). A default value — `\def\@author{}`, LaTeX's "No \author given" warning — reads nothing and is
/// not kept. The unclaimed-text net's (OXIDIZED_DESIGN_DIVERGENCES #953).
pub(crate) fn keep_class_author_reader() {
  let author = T_CS!("\\@author");
  let Some(Stored::Expandable(d)) = lookup_meaning(&author) else {
    return;
  };
  if d.get_origin() != DefinitionOrigin::File
    || d
      .get_parameters()
      .is_some_and(|p| !p.get_parameters().is_empty())
  {
    return;
  }
  // (a raw file's `\@author` made since the reader was kept, which is no reader, replaces it: the title page prints that
  // one — review rev98c N2; the same definition, a later file's load that left it, keeps it)
  if let Some(Stored::Expandable(kept)) = lookup_value(CLASS_AUTHOR_READER)
    && !Rc::ptr_eq(&kept, &d)
  {
    assign_value(CLASS_AUTHOR_READER, Stored::None, Some(Scope::Global));
  }
  let Some(ExpansionBody::Tokens(body)) = d.get_expansion() else {
    return;
  };
  let reads = body.unlist_ref().iter().any(|t| {
    t.get_catcode() == Catcode::CS
      && match lookup_meaning(t) {
        Some(Stored::Expandable(e)) => matches!(
          e.get_origin(),
          DefinitionOrigin::File | DefinitionOrigin::Binding | DefinitionOrigin::Document
        ),
        Some(Stored::Register(r)) => matches!(r.register_type, RegisterType::Tokens),
        _ => false,
      }
  });
  if !reads {
    return;
  }
  for setter in ["\\lx@dropped@author", "\\author"] {
    if let Some(Stored::Expandable(setter)) = lookup_meaning(&T_CS!(setter))
      && setter.get_origin() == DefinitionOrigin::File
      && let Some(ExpansionBody::Tokens(setter)) = setter.get_expansion()
      && defined_stores(setter.unlist_ref()).contains(&author)
    {
      return;
    }
  }
  assign_value(
    CLASS_AUTHOR_READER,
    Stored::Expandable(d),
    Some(Scope::Global),
  );
}

/// The state holding the class's `\@author` reader ([`keep_class_author_reader`]): a value, not a meaning, so the raw
/// files' code (frontmatter_stores.rs `ClassReaders::survey`) does not read it as one more macro of theirs.
pub(crate) const CLASS_AUTHOR_READER: &str = "lx_class_author_reader";

/// The token body of the class's `\@author` reader ([`keep_class_author_reader`]), if one was kept.
pub(crate) fn class_author_reader_body() -> Option<Tokens> {
  match lookup_value(CLASS_AUTHOR_READER) {
    Some(Stored::Expandable(d)) => match d.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
      _ => None,
    },
    _ => None,
  }
}

/// The control sequences a body defines with `\def`, `\gdef`, `\edef` or `\xdef` (the targets the lock's drop gives an
/// empty definition, state.rs).
fn defined_stores(body: &[Token]) -> Vec<Token> {
  let definers = ["\\def", "\\gdef", "\\edef", "\\xdef"];
  let mut stores: Vec<Token> = Vec::new();
  for (i, t) in body.iter().enumerate() {
    if t.get_catcode() == Catcode::CS
      && t.with_cs_name(|n| definers.contains(&n))
      && let Some(target) = body.get(i + 1)
      && matches!(target.get_catcode(), Catcode::CS | Catcode::ACTIVE)
      && !stores.contains(target)
    {
      stores.push(*target);
    }
  }
  stores
}

/// Whether two meanings are the same definition (the same definition object, not an equal copy; the same character for
/// a `\let` to one).
fn same_meaning(a: Option<&Stored>, b: Option<&Stored>) -> bool {
  match (a, b) {
    (None, None) => true,
    (Some(Stored::Expandable(x)), Some(Stored::Expandable(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::Primitive(x)), Some(Stored::Primitive(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::MathPrimitive(x)), Some(Stored::MathPrimitive(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::Constructor(x)), Some(Stored::Constructor(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::Conditional(x)), Some(Stored::Conditional(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::Register(x)), Some(Stored::Register(y))) => Rc::ptr_eq(x, y),
    (Some(Stored::Token(x)), Some(Stored::Token(y))) => x == y,
    _ => false,
  }
}

/// Each of [`FRONTMATTER_ENTRY_POINTS`] a local no-op ([`inert_copy`]).
fn inert_frontmatter() -> Result<()> {
  for cs in FRONTMATTER_ENTRY_POINTS {
    if let Some(inert) = inert_copy(&T_CS!(cs))? {
      assign_meaning(&T_CS!(cs), inert, Some(Scope::Local));
    }
  }
  Ok(())
}

/// A copy of the definition of `cs` that reads its arguments and does nothing; `None` where it has none.
fn inert_copy(cs: &Token) -> Result<Option<Stored>> {
  let Some(definition) = lookup_definition(cs)? else {
    return Ok(None);
  };
  let empty = Some(ExpansionBody::Tokens(Tokens::default()));
  let inert = Expandable::new(*cs, definition.get_parameters().cloned(), empty, None)?;
  Ok(Some(Stored::Expandable(Rc::new(inert))))
}

/// The kernel's frontmatter entry points a replayed class setter (`replay_class_setter`, in the replay's group,
/// `\lx@replay@inert`) and a class's print on a cover (`cover_print`) must not reach: the kernel's part has the field. The
/// kernel's `\maketitle` with them, which a class's begin code or a printing `\author` may call (cmmse2008.cls:146
/// `\newenvironment{abstract}{\maketitle\makeauthors…`, 0806.4576): it placed the title and authors in the discarded
/// output and kept its cleanup. An empty macro, not `\relax`, which the AMS classes' `\ifx\maketitle\relax` reads as a
/// `\maketitle` already run ("Abstract should precede \maketitle", cmfne.cls, 2210.02246).
const FRONTMATTER_ENTRY_POINTS: [&str; 16] = [
  "\\maketitle",
  "\\lx@add@frontmatter",
  "\\lx@add@frontmatter@container",
  "\\lx@add@frontmatter@now",
  "\\lx@add@frontmatter@until",
  "\\lx@annotate@frontmatter",
  "\\lx@annotate@frontmatter@now",
  "\\lx@request@frontmatter@annotation",
  "\\lx@add@authors",
  "\\lx@add@authors@adaptive",
  "\\lx@add@authors@append",
  "\\lx@add@authors@list",
  "\\lx@add@creator@rdf",
  "\\lx@author@flush",
  "\\lx@author@handed",
  "\\lx@author@trailing",
];

/// Whether the class `\maketitle` the lock dropped takes a plain optional
/// argument (`\renewcommand*{\maketitle}[1][]{…}`) and nothing else.
fn dropped_maketitle_takes_options() -> bool {
  match lookup_meaning(&T_CS!("\\lx@dropped@maketitle")) {
    Some(Stored::Expandable(ref d)) => d.get_parameters().is_some_and(|p| {
      let params = p.get_parameters();
      // `Optional` is the plain `[…]` (with or without a default); not `OptionalMatch`.
      params.len() == 1 && params[0].name == pin!("Optional")
    }),
    _ => false,
  }
}

/// How the class's `\@maketitle` takes parameters (`\def\@maketitle#1{…}`, iaus.cls:824-868, 0801.1806).
#[derive(Clone, Copy, PartialEq, Eq)]
enum MaketitleParameters {
  /// None: `\@maketitle` alone runs it.
  None,
  /// The `{}` the title-page deposit gives it: one per undelimited mandatory parameter (an optional one reads none).
  Braces(usize),
  /// A delimited one, which no argument the deposit supplies can end.
  Delimited,
}

/// The parameters of the class's `\@maketitle` ([`MaketitleParameters`]).
fn maketitle_parameters() -> MaketitleParameters { parameters_of(&T_CS!("\\@maketitle")) }

/// The parameters of a macro read as an `\@maketitle`'s ([`MaketitleParameters`]).
fn parameters_of(cs: &Token) -> MaketitleParameters {
  let Some(Stored::Expandable(d)) = lookup_meaning(cs) else {
    return MaketitleParameters::None;
  };
  let Some(params) = d.get_parameters() else {
    return MaketitleParameters::None;
  };
  let params = params.get_parameters();
  if params.is_empty() {
    return MaketitleParameters::None;
  }
  let mut braces = 0;
  for p in params.iter() {
    if p.name == pin!("Plain") {
      braces += 1;
    } else if p.name != pin!("Optional") {
      return MaketitleParameters::Delimited;
    }
  }
  MaketitleParameters::Braces(braces)
}

/// Is the class's `\@maketitle` left to the replay of the class's `\maketitle`, which runs it as TeX does: after the
/// definitions it makes first (eptcs.cls:73-89 `\providecommand{\publicationstatus}`), and with its arguments
/// (iaus.cls:824-868 `\@maketitle{n}`, 0801.1806)? The deposit runs it only where no replay did.
fn maketitle_left_to_replay() -> bool {
  (maketitle_parameters() != MaketitleParameters::None || lookup_bool(TITLE_BLOCK_RUNS))
    && replays_class_maketitle()
}

/// Does the class's own `\maketitle` run its `\@maketitle` at this `\maketitle`, as the title-page reading saw it
/// ([`note_title_block`])? Its body may name it only to relax it (SCITEPRESS.sty, 2609.25685), or in the branch not
/// taken, and may run it through another macro.
const TITLE_BLOCK_RUNS: &str = "lx_title_block_runs";

/// Does that `\@maketitle` print the title? Then a `\@title` beside it cites it; else it is the title itself, which the
/// frontmatter prints (`\@settitle` emptied, the title set between rules by the `\maketitle`: 2607.12944).
pub(super) const TITLE_BLOCK_PRINTS_TITLE: &str = "lx_title_block_prints_title";

/// Notes [`TITLE_BLOCK_RUNS`] and [`TITLE_BLOCK_PRINTS_TITLE`] for the title-page runs of this `\maketitle`.
fn note_title_block() -> Result<()> {
  let block = if replays_class_maketitle() {
    title_page_reading::title_page_reading()?.block
  } else {
    None
  };
  AssignValue!(TITLE_BLOCK_RUNS => block.is_some(), Some(Scope::Global));
  AssignValue!(TITLE_BLOCK_PRINTS_TITLE => block == Some(true), Some(Scope::Global));
  cited_title::note_title();
  Ok(())
}

/// The fields read as set where one read empty turns the class's `\maketitle` from its `\@maketitle`
/// (`\ifx\@author\@empty Anonymous\else\@maketitle\fi`): they print nothing, and are not `\@empty`.
const FIELDS_SET: &str = r"\let\@author\lx@held@field\let\@date\lx@held@field\ifx\@title\@empty\let\@title\lx@held@field\fi";

/// Does the replay miss the class's `\@maketitle`, its fields read empty? Tried, and undone.
fn replay_misses_block() -> Result<bool> {
  let Some(replay) = title_page_replay_tokens(&[]) else {
    return Ok(false);
  };
  cited_title::take_block_run();
  let (tried, _) = replaying(|| digest_speculatively(replay, |_| ()));
  let missed = cited_title::take_block_run().is_none();
  Ok(tried?.is_some_and(|run| run.undone && run.read.is_some()) && missed)
}

/// A replay ([`title_page_replay_tokens`]) that notes the footnote mark in force where the class's code ends.
fn noting_the_footnote_mark(replay: Tokens) -> Tokens {
  let mut replay = replay.unlist();
  let end = replay.len().saturating_sub(1);
  replay.insert(end, T_CS!("\\lx@replay@footnote@mark"));
  Tokens::new(replay)
}

/// The `\thefootnote` a class's `\maketitle` sets in no group of its own stays in force after it, for the body's notes
/// (tADP2e.cls:447, 1509.06411; gOMS2e.cls:313, 1609.04982), unless it prints nothing (fcaa.cls, 1812.09734).
/// `fields_empty`: the replay read the title fields as empty, so one with them set, undone, has the word.
fn keep_the_footnote_mark(mark: Stored, fields_empty: bool) -> Result<()> {
  let thefootnote = T_CS!("\\thefootnote");
  if lookup_definition_stored(&thefootnote)?.as_ref() == Some(&mark) {
    return Ok(());
  }
  let mark = if fields_empty
    && let Some(replay) = title_page_replay_tokens(&mouth::tokenize_internal(FIELDS_SET).unlist())
  {
    let (tried, _) = replaying(|| digest_speculatively(noting_the_footnote_mark(replay), |_| ()));
    cited_title::take_block_run();
    let noted = REPLAYED_FOOTNOTE_MARK.take();
    let clean = tried?.is_some_and(|run| run.errors == 0);
    noted.filter(|_| clean).unwrap_or(mark)
  } else {
    mark
  };
  let in_force = |mark: Stored| {
    let key = meaning_key(&thefootnote);
    assign_internal(TableName::Meaning, key, mark, Some(Scope::Local));
  };
  // (what it prints for the first note)
  push_stack_frame(false);
  in_force(mark.clone());
  let first = mouth::tokenize_internal(r"\c@footnote\@ne\relax\thefootnote");
  let printed = digest_speculatively(first, |mark| {
    let mut text = String::new();
    ink_text(mark, &mut text);
    text
  });
  pop_stack_frame(false)?;
  let printed = printed?.and_then(|run| run.read);
  if printed.is_some_and(|text| !text.trim().is_empty()) {
    in_force(mark);
  }
  Ok(())
}

/// Runs the class's `\maketitle` with `run`, and gives what its `\insert`s set: its code read as the class's, so that a
/// `\def` of a locked name it makes stays refused (state.rs `install_definition`), not a document override.
fn replaying<T>(run: impl FnOnce() -> Result<T>) -> (Result<T>, Vec<Digested>) {
  AssignValue!("lx_depositing_class_maketitle" => true, Some(Scope::Global));
  AssignValue!("lx_depositing_frontmatter_fields" => true, Some(Scope::Global));
  AssignValue!("lx_deposit_inserts" => Stored::VecDigested(Vec::new()), Some(Scope::Global));
  let ran = with_origin(DefinitionOrigin::File, run);
  let inserts = take_deposit_inserts();
  AssignValue!("lx_depositing_class_maketitle" => false, Some(Scope::Global));
  AssignValue!("lx_depositing_frontmatter_fields" => false, Some(Scope::Global));
  (ran, inserts)
}

/// Does the title-page deposit run the class's `\@maketitle` (ahead of the replay)? Not LaTeX's own (the kernel's
/// marker alone: nothing to deposit, as `\@empty`), nor one left to the replay ([`maketitle_left_to_replay`]), nor one
/// that would never end (`own_title_page_never_ends`).
pub(crate) fn title_page_deposits() -> bool { !maketitle_left_to_replay() && has_title_block() }

/// Has the class an `\@maketitle` of its own to run, in the deposit or in the replay?
fn has_title_block() -> bool {
  !maketitle_is_kernels() && !crate::frontmatter_stores::own_title_page_never_ends()
}

/// Gives back the operand values set before the title-page deposit (`gullet::set_operand_values`).
struct OperandValues(Vec<(Token, Tokens)>);
impl Drop for OperandValues {
  fn drop(&mut self) { set_operand_values(std::mem::take(&mut self.0)); }
}

/// The kernel's title fields and their setters as the title-page deposit and replay read them: empty (the frontmatter
/// carries them), the setters only setting the field a class body reads (`\lx@deposit@setters`).
const TITLE_PAGE_FIELDS: &str = r"\let\@title\@empty\let\@author\@empty\let\@date\@empty\let\@thanks\@empty\let\thetitle\@empty\let\theauthor\@empty\let\thedate\@empty\lx@deposit@setters";

/// What the title-page deposit, the replay and the block in the replay read before the class's code: the kernel's
/// fields and the stores the frontmatter carries as empty, the labels it holds taken out of the class's macros.
pub(super) fn fields_as_held() -> String {
  s!(
    r"{TITLE_PAGE_FIELDS}\let\and\relax\lx@captured@stores\lx@dropped@env@stores\lx@replay@records"
  )
}

/// The title-page deposit (`\lx@deposit@maketitle`): the class's `\@maketitle`, unless empty, in a group with the
/// kernel's fields and the stores the frontmatter carries read as empty. `inject`: definitions made just before
/// `\@maketitle` runs — a speculative run's sentinel values (frontmatter_stores.rs `before_title_page_runs`).
pub(crate) fn title_page_deposit_tokens(inject: &[Token]) -> Tokens {
  if !title_page_deposits() {
    return Tokens::default();
  }
  deposit_tokens(inject)
}

/// The class's `\@maketitle` as a deposit prints it, whichever run makes it: one left to the replay stays on the page
/// when that replay is dropped, too (2605.17150). `inject`: as [`title_page_deposit_tokens`].
pub(crate) fn title_page_block_tokens(inject: &[Token]) -> Tokens {
  if has_title_block() {
    deposit_tokens(inject)
  } else {
    Tokens::default()
  }
}

/// The deposit a replay left `\@maketitle` to ([`maketitle_left_to_replay`]) makes after all when that replay is
/// dropped without it: the `\@maketitle` saved before the replay (`\lx@saved@maketitle`), which a class's
/// `\maketitle` may have relaxed after running it (iaus.cls:847), restored in the deposit's group.
fn title_page_fallback_deposit_tokens() -> Tokens { deposit_tokens_of(&[], true) }

/// [`title_page_deposit_tokens`], made: `\@maketitle` given an `{}` per undelimited mandatory parameter, as nothing
/// supplies its arguments here — without them it read the deposit's closing brace, leaving its group open to
/// `\end{document}` (0801.1806). One with a delimited parameter is not deposited.
fn deposit_tokens(inject: &[Token]) -> Tokens { deposit_tokens_of(inject, false) }

/// [`deposit_tokens`] of `\@maketitle`, or (`saved`) of its meaning saved before the replay, restored in the group.
fn deposit_tokens_of(inject: &[Token], saved: bool) -> Tokens {
  let maketitle = if saved {
    T_CS!("\\lx@saved@maketitle")
  } else {
    T_CS!("\\@maketitle")
  };
  let braces = match parameters_of(&maketitle) {
    MaketitleParameters::None => 0,
    MaketitleParameters::Braces(n) => n,
    MaketitleParameters::Delimited => return Tokens::default(),
  };
  let mut tokens = vec![T_CS!("\\ifx"), maketitle];
  tokens.extend(mouth::tokenize_internal(r"\@empty\else{").unlist());
  if saved {
    tokens.extend([T_CS!("\\let"), T_CS!("\\@maketitle"), maketitle]);
  }
  tokens.extend(mouth::tokenize_internal(TeXString::assembled(fields_as_held())).unlist());
  tokens.extend_from_slice(inject);
  tokens.push(T_CS!("\\@maketitle"));
  for _ in 0..braces {
    tokens.extend([T_BEGIN!(), T_END!()]);
  }
  tokens.extend(mouth::tokenize_internal(r"}\fi").unlist());
  Tokens::new(tokens)
}

/// The replay of the class's own refused `\maketitle` (`\lx@dropped@maketitle`, `\lx@deposit@maketitle`), in a group
/// with the fields read as the deposit reads them, `\thanks` gobbled beside the title block
/// ([`cited_title::replay_thanks`]) and `\@maketitle` relaxed where the deposit ran it, or the title block where the
/// body runs it ([`maketitle_left_to_replay`]), with the options the kernel `\maketitle` read for a
/// `\maketitle[<options>]` body (`\lx@maketitle@withopt`). A call of the kernel's `\maketitle` from the body (`\let\@origmaketitle\maketitle` …
/// `\def\maketitle{…\@origmaketitle}`) runs `\@maketitle` alone there (`\lx@replay@maketitle`): the
/// frontmatter is not made a second time (a second `\maketitle` superseding the first handed the class's keywords
/// store on as a note beside the deposit's "Key words: lensing",
/// `perfect_kernel_batch77i::unset_store_reads_as_the_title_page_tests_it`, replayed since #906).
/// `None` when it is not replayed: a body that takes arguments other than those options, one whose vocabulary is not
/// defined here (`body_vocabulary_is_defined`), or while a replay runs (not re-entrant). `inject`: as
/// [`title_page_deposit_tokens`].
pub(crate) fn title_page_replay_tokens(inject: &[Token]) -> Option<Tokens> {
  if !replays_class_maketitle() {
    return None;
  }
  let maketitle = if !maketitle_left_to_replay() {
    r"\let\@maketitle\relax".to_string()
  } else if maketitle_parameters() == MaketitleParameters::None {
    cited_title::title_block()
  } else {
    String::new()
  };
  let mut replay = vec![T_BEGIN!()];
  replay.extend(
    mouth::tokenize_internal(TeXString::assembled(s!(
      r"{}{maketitle}\let\thanks\lx@replay@thanks\let\lx@maketitle@body\lx@replay@maketitle",
      fields_as_held()
    )))
    .unlist(),
  );
  replay.extend_from_slice(inject);
  replay.push(T_CS!("\\lx@dropped@maketitle"));
  if let Some(Stored::Expandable(ref o)) = lookup_meaning(&T_CS!("\\lx@maketitle@opts"))
    && let Some(ExpansionBody::Tokens(opts)) = o.get_expansion()
  {
    replay.extend(opts.unlist_ref().iter().copied());
  }
  replay.push(T_END!());
  Some(Tokens::new(replay))
}

/// The class's whole title page as pdflatex runs it at `\maketitle`: the class's own refused `\maketitle` when it is
/// replayable ([`title_page_replay_tokens`]'s conditions), else LaTeX's, which runs `\@maketitle` — the class's, or
/// a stand-in for article.cls's (TL 2025 article.cls:236-251) printing `\@title`, `\@author` and `\@date` when no raw
/// file defined one. A call of the kernel's `\maketitle` from the class's (`\let\@origmaketitle\maketitle`,
/// sigplanconf.cls) is LaTeX's here too: its `\lx@maketitle@body` runs `\@maketitle`. The fields hold the document's
/// values; labels and index entries are gobbled, while a footnote is typeset, and an author's note (`\thanks`,
/// `\@firstofone` here) is typeset in place, as a store the class prints in one is printed (review probes `fn`: "KW:
/// alpha, beta" in the title page's footnote;
/// `fnt`: `\@author\thanks{KW: \@keywords}`). The stand-in runs `\@author` as article.cls:246-248 does, inside
/// `\begin{tabular}[t]{c}…\end{tabular}`, with `\and` as the document has it: the kernel's is a whatsit printing no
/// word, a word end for `ink_word_text` as latex.ltx's column break is in print (`Inst X\and Bob` is no word "XBob"); a
/// class's or document's printing a word (`\def\and{\unskip\ und\ \ignorespaces}`) prints it; and a document's copy of
/// latex.ltx's column break (`\end{tabular}\hskip 1em \@plus.17fil\begin{tabular}[t]{c}`) closes and reopens the
/// stand-in's tabular, so every column after it stays in the print (FX25, FX25b: 1409.7028, 2103.04211; the `\relax`
/// `\and` was let to left no material, so a loss beside it read as one unknown word, uncounted: RR1 gap 24,
/// 2511.15315).
/// `inject`: as [`title_page_deposit_tokens`].
/// The stand-in stands where LaTeX's `\@maketitle` would: at the kernel's marker (`\lx@kernel@maketitle`), which a
/// raw file's or the document's addition to it (`\g@addto@macro\@maketitle`) or `\let` copy keeps, so the addition
/// runs as written around it; and in place of a `\@maketitle` no raw file, binding or document defined (TP1), or one
/// the `\maketitle` that runs never runs ([`own_maketitle`], TP1b). A document's own `\@maketitle` otherwise runs as
/// written, as pdflatex runs it (TP0's probe p2: a title-only one prints "A Title",
/// where the stand-in printed the authors too).
pub(crate) fn title_page_print_tokens(inject: &[Token]) -> Tokens {
  let mut run = mouth::tokenize_internal(
    r"{\let\thanks\@firstofone\let\label\@gobble\let\index\@gobble\let\lx@maketitle@body\lx@print@maketitle",
  )
  .unlist();
  // (the class's own `\@author` the kernel's or a binding's replaced, which pdflatex's title page prints:
  // [`keep_class_author_reader`])
  if lookup_value(CLASS_AUTHOR_READER).is_some() {
    run.push(T_CS!("\\lx@class@author@reader"));
  }
  // (the title and the date stand in article.cls's `{center}`, whose `\\` is LaTeX's)
  run.extend(
    mouth::tokenize_internal(
      r"\def\lx@kernel@maketitle{\lx@title@page@stand@in{\let\\\@normalcr\@title\par}{\begin{tabular}[t]{c}\@author\end{tabular}\par}{\let\\\@normalcr\@date\par}}",
    )
    .unlist(),
  );
  if !own_maketitle() {
    run.extend(mouth::tokenize_internal(r"\let\@maketitle\lx@kernel@maketitle").unlist());
  }
  run.extend_from_slice(inject);
  if replays_class_maketitle() {
    run.push(T_CS!("\\lx@dropped@maketitle"));
    if let Some(Stored::Expandable(ref o)) = lookup_meaning(&T_CS!("\\lx@maketitle@opts"))
      && let Some(ExpansionBody::Tokens(opts)) = o.get_expansion()
    {
      run.extend(opts.unlist_ref().iter().copied());
    }
  } else {
    run.push(T_CS!("\\lx@print@maketitle"));
  }
  run.push(T_END!());
  Tokens::new(run)
}

/// Is `\@maketitle` a raw file's, a binding's or the document's, and the title page in force
/// ([`title_page_print_tokens`] runs it as written, its stand-in for article.cls's only at the kernel's marker it may
/// hold)? Not the kernel's own ([`maketitle_is_kernels`]), nor an empty one. One a raw file or the document defined is
/// the page in force only where the `\maketitle` that runs runs `\@maketitle` (TP1b, OXIDIZED_DESIGN_DIVERGENCES #953):
/// a class's or the document's own refused `\maketitle`, which the run replays ([`replays_class_maketitle`]: it reaches
/// `\@maketitle` or not as written), else the document class's, as its binding declares it (`fm_class_maketitle_runs`:
/// amsart's, IEEEtran's, mnras's do; elsarticle's and acmart's never do, so pdflatex prints none of a document's
/// `\@maketitle` there; article's, report's and book's do only without their title page, as their `\if@titlepage`
/// stood after their options, TP1c). Under a class no binding declares (REVTeX), a document's is not taken for its
/// page, and a raw file's is, as before the reading ran the document's own.
pub(crate) fn own_maketitle() -> bool {
  let origin = match lookup_meaning(&T_CS!("\\@maketitle")) {
    Some(Stored::Expandable(ref d)) if matches!(d.get_expansion(), Some(ExpansionBody::Tokens(body)) if !body.is_empty()) => {
      d.get_origin()
    },
    _ => return false,
  };
  match origin {
    DefinitionOrigin::Binding => !maketitle_is_kernels(),
    DefinitionOrigin::File | DefinitionOrigin::Document => {
      replays_class_maketitle()
        || fm_class_maketitle_runs().unwrap_or(origin == DefinitionOrigin::File)
    },
    _ => false,
  }
}

/// LaTeX's own `\@maketitle` and its marker, and the title-page reading's marks with the characters
/// [`ink_word_text`] reads for them, as [`load`] defined them.
struct KernelTitleDefs {
  maketitle: Option<Rc<dyn Definition>>,
  marker:    Option<Rc<dyn Definition>>,
  marks:     [(Option<Rc<dyn Definition>>, char); 6],
}

thread_local! {
  static KERNEL_TITLE_DEFS: RefCell<Option<KernelTitleDefs>> = const { RefCell::new(None) };
}

/// Is `definition` the one [`load`] made of `pick`'s?
fn is_kernel_title_def(
  definition: &Rc<dyn Definition>,
  pick: impl Fn(&KernelTitleDefs) -> Option<&Rc<dyn Definition>>,
) -> bool {
  KERNEL_TITLE_DEFS.with_borrow(|defs| {
    defs
      .as_ref()
      .and_then(pick)
      .is_some_and(|kernel| Rc::ptr_eq(kernel, definition))
  })
}

/// Is `cs`'s meaning LaTeX's own `\@maketitle` or its marker (`\lx@kernel@maketitle`), by identity — `\@maketitle` as
/// the kernel defined it, a `\let` copy of it, or the marker reached in an addition to it?
pub(crate) fn is_latex_maketitle(cs: &Token) -> bool {
  lookup_definition(cs)
    .ok()
    .flatten()
    .is_some_and(|definition| {
      is_kernel_title_def(&definition, |defs| defs.maketitle.as_ref())
        || is_kernel_title_def(&definition, |defs| defs.marker.as_ref())
    })
}

/// Is `\@maketitle` the kernel's (LaTeX's page, which prints the frontmatter: nothing to deposit)?
pub(crate) fn maketitle_is_kernels() -> bool {
  lookup_definition(&T_CS!("\\@maketitle"))
    .ok()
    .flatten()
    .is_some_and(|definition| is_kernel_title_def(&definition, |defs| defs.maketitle.as_ref()))
}

/// The character [`ink_word_text`] reads for a mark of the title-page reading's run (`definition`, a whatsit's), by its
/// definition: where `\@author` begins, where what a document appended to it begins and where it ends.
pub(crate) fn title_page_mark(definition: &Rc<dyn Definition>) -> Option<char> {
  KERNEL_TITLE_DEFS.with_borrow(|defs| {
    defs.as_ref().and_then(|defs| {
      defs
        .marks
        .iter()
        .find(|(mark, _)| {
          mark
            .as_ref()
            .is_some_and(|mark| Rc::ptr_eq(mark, definition))
        })
        .map(|(_, c)| *c)
    })
  })
}

/// Is the class's own refused `\maketitle` replayed ([`title_page_replay_tokens`], and so run by
/// [`title_page_print_tokens`])? Not while a replay runs (not re-entrant), nor a body that takes arguments other than
/// a plain `[<options>]`, nor one whose vocabulary is not defined here (`body_vocabulary_is_defined`).
pub(crate) fn replays_class_maketitle() -> bool {
  if lookup_bool("lx_depositing_class_maketitle") {
    return false;
  }
  match lookup_meaning(&T_CS!("\\lx@dropped@maketitle")) {
    Some(Stored::Expandable(ref d)) => {
      (d.get_parameters()
        .is_none_or(|p| p.get_parameters().is_empty())
        || dropped_maketitle_takes_options())
        && match d.get_expansion() {
          Some(ExpansionBody::Tokens(body)) => {
            body_vocabulary_is_defined(body.unlist_ref(), "\\maketitle")
          },
          _ => false,
        }
    },
    _ => false,
  }
}

/// What a speculative title-page run ([`title_page_probe_run`], [`checks_run`]) gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SpeculativeRun {
  /// The text the run typeset, as [`ink_text`] reads it (in its own case: a caller lower-cases it where it matches a
  /// sentinel).
  Printed(String),
  /// The run ended in a Fatal error of its own, discarded with it: it printed nothing, and no title page the document
  /// makes is like it (a value only the sentinels give may raise it).
  Aborted,
  /// No run was made or kept: no journal could open (one is already open), or its assignments could not be undone.
  Unavailable,
  /// A check's run (`speculative_word_run`, [`note_title_page_print`]) read all it may
  /// (`title_page_check::check_run_budget`), or had no reads left, and was abandoned: the tokens it read.
  OverBudget(usize),
}

/// Digest title-page code speculatively (`tokens`: [`title_page_print_tokens`], [`title_page_deposit_tokens`],
/// [`title_page_replay_tokens`]) and return the text it typesets ([`ink_text`]); nothing of it stays:
/// its output is discarded, its assignments undone (`AssignmentJournalGuard::rollback`), its diagnostics discarded and
/// its terminal output muted,
/// the groups it left open closed in a reading context of their own (as `replay_dropped_class_code` closes a
/// setter's), the tokens being invoked and the active conditionals put back as they were ([`StomachMark`]). While it runs the frontmatter is frozen and no refused setter is replayed (`lx_replaying_class_setter`),
/// a `{titlepage}` builds no `ltx:titlepage` (`lx_depositing_frontmatter_fields`) and no deposit re-enters
/// (`lx_depositing_class_maketitle`). [`SpeculativeRun::Unavailable`] when no journal can open (one is already open)
/// or when the run's assignments could not be undone (it then keeps its diagnostics, and the global assignments it
/// made — a class's `\xdef\@x{\@store}` with a sentinel value — stay: OXIDIZED_DESIGN_DIVERGENCES #767's residuals). A
/// run that raised errors still gives its text: an error is TeX's recovery, which typesets on (an internal our
/// emulation of the class lacks becomes an `<ltx:ERROR>` holding its name), as pdflatex typesets what the title page
/// prints. A resource Fatal of the run propagates (Fatal stays Fatal), as does one whose run could not be undone; any
/// other Fatal is the run's alone — the document never makes it, and a sentinel value may cause it —, discarded with
/// its diagnostics (an Info says so): [`SpeculativeRun::Aborted`]. The sentinel probes' runs, made by the title-page
/// reading's builder under its one read budget ([`checks_run`]; TP3, OXIDIZED_DESIGN_DIVERGENCES #953): over it, its
/// caller falls back to the code walk and the check's Warning names it. `isolated`: in a mouth of its own, so a begin
/// code reading ahead to its `\end` (smfart.cls:506-520) meets the end of `tokens`, never the document's text.
pub(crate) fn title_page_probe_run(tokens: Tokens, isolated: bool) -> Result<SpeculativeRun> {
  Ok(match checks_run(tokens, isolated, &[(ink_text, None)])? {
    Ok(mut texts) => SpeculativeRun::Printed(texts.swap_remove(0)),
    Err(SpeculativeRun::OverBudget(read)) => {
      note_check_left_out(
        s!("a sentinel run of the class's title page, after {read} tokens read"),
        0,
      );
      SpeculativeRun::OverBudget(read)
    },
    Err(run) => run,
  })
}

/// [`title_page_probe_run`], with what the class's title block printed in it where the run is the replay's and reached it.
pub(crate) fn title_page_probe_run_and_block(
  tokens: Tokens,
  isolated: bool,
) -> Result<(SpeculativeRun, Option<String>)> {
  cited_title::take_block_run();
  let run = title_page_probe_run(tokens, isolated);
  let block = cited_title::take_block_run();
  let run = run?;
  let block = block.map(|block| {
    let mut text = String::new();
    for printed in &block.boxes {
      ink_text(printed, &mut text);
    }
    text
  });
  Ok((run, block))
}

/// [`title_page_probe_run`] isolated, no title page's: a run over budget is no part of the check's, so it notes none.
/// What a few lines of a displaced store typeset (frontmatter_stores.rs `typeset_pieces`).
pub(crate) fn speculative_text_run(tokens: Tokens) -> Result<SpeculativeRun> {
  Ok(match checks_run(tokens, true, &[(ink_text, None)])? {
    Ok(mut texts) => SpeculativeRun::Printed(texts.swap_remove(0)),
    Err(run) => run,
  })
}

/// [`title_page_probe_run`] isolated, its text read with where its words end ([`ink_word_text`], each `\insert`'s material
/// after an [`INK_INSERT`]), the field ledger put back as [`note_title_page_print`] puts it back: what an argument a
/// binding's frontmatter command never digests prints (`base_utilities::frontmatter::title_page_check`
/// `end_frontmatter_entry_digestion`, OXIDIZED_DESIGN_DIVERGENCES #953 "106t").
pub(crate) fn speculative_word_run(tokens: Tokens) -> Result<SpeculativeRun> {
  checks_word_run(tokens, true)
}

/// A run of the title-page check's, read by [`ink_word_text`], under the check's read budget
/// (`title_page_check::check_run_budget`; none left, no run), the field ledger put back and the boxes the run stamped
/// unstamped, as the observer's rehearsal does: a register's box `\usebox` hands back to the fields, stamped, became an
/// `ltx:text` of its own in the document.
fn checks_word_run(tokens: Tokens, isolated: bool) -> Result<SpeculativeRun> {
  Ok(
    match checks_run(tokens, isolated, &[(ink_word_text, Some(INK_INSERT))])? {
      Ok(mut texts) => SpeculativeRun::Printed(texts.swap_remove(0)),
      Err(run) => run,
    },
  )
}

/// [`checks_word_run`], its material read by each of `readers` ([`speculative_run_read`]).
fn checks_run(
  tokens: Tokens,
  isolated: bool,
  readers: &[RunReader],
) -> Result<std::result::Result<Vec<String>, SpeculativeRun>> {
  let Some(budget) = check_run_budget() else {
    return Ok(Err(SpeculativeRun::OverBudget(0)));
  };
  let left = check_reads_left();
  let ledger = FieldLedgerScope::begin();
  let run = speculative_run_read(tokens, isolated, readers, budget);
  drop(ledger);
  DebugFeature!(
    "frontmatter",
    "FRONT the check's run read {} tokens",
    left - check_reads_left()
  );
  run
}

/// What the class's whole title page prints at this `\maketitle`, read with where its words end, noted for the check of
/// its words against the output (`base_utilities::frontmatter::title_page_check`, OXIDIZED_DESIGN_DIVERGENCES #953): the
/// title-page reading's ([`title_page_reading::title_page_reading`]), with what it prints without what a document
/// appended to `\@author` where the title page in force is known not to print that (the check reports a lost word only
/// the appended text prints as one the page annotates, an Info: FX27). Not inside a deposit or a replay (the title page
/// they run is this one), nor when no run can be made or kept. True when the run printed `\@title` or `\@author`: the
/// title block prints at this `\maketitle`.
pub(crate) fn note_title_page_print() -> Result<bool> {
  if lookup_bool("lx_depositing_class_maketitle") || lookup_bool("lx_replaying_class_setter") {
    return Ok(false);
  }
  let reading = title_page_reading::title_page_reading()?;
  match reading.outcome {
    title_page_reading::RunOutcome::Printed => {
      DebugFeature!(
        "frontmatter",
        "FRONT the title page prints: {}",
        reading.words.replace(INK_SEAM, "|")
      );
      let untailed = (reading.tail_printed() == Some(false) && reading.untailed != reading.words)
        .then_some(reading.untailed.as_str());
      note_title_page_printed(&reading.words, untailed);
    },
    title_page_reading::RunOutcome::OverBudget(read) => {
      note_check_left_out(s!("the class's title page, after {read} tokens read"), 0)
    },
    title_page_reading::RunOutcome::Aborted | title_page_reading::RunOutcome::Unavailable => {},
  }
  Ok(
    reading.outcome == title_page_reading::RunOutcome::Printed
      && (reading.title || reading.author.printed),
  )
}

/// A text reader of a speculative run's material, with the mark it sets before each `\insert`'s ([`checks_run`]).
pub(crate) type RunReader = (fn(&Digested, &mut String), Option<char>);

/// The speculative run ([`title_page_probe_run`]), its material read by each of `readers` in turn: their texts when it
/// printed, else how it ended. It reads `budget` tokens at most (`gullet::read_budget`): past them it is abandoned and
/// rolled back as a failed run is, its diagnostics discarded, and gives [`SpeculativeRun::OverBudget`] — never a Fatal,
/// even when its assignments could not be undone —, counted as having read what it read, its conditionals by no limit.
fn speculative_run_read(
  tokens: Tokens,
  isolated: bool,
  readers: &[RunReader],
  budget: usize,
) -> Result<std::result::Result<Vec<String>, SpeculativeRun>> {
  let Some(journal) = begin_assignment_journal() else {
    return Ok(Err(SpeculativeRun::Unavailable));
  };
  let _speculative = speculative_digestion();
  const FLAGS: [&str; 3] = [
    "lx_replaying_class_setter",
    "lx_depositing_frontmatter_fields",
    "lx_depositing_class_maketitle",
  ];
  let saved: Vec<bool> = FLAGS.iter().map(|flag| lookup_bool(flag)).collect();
  for flag in FLAGS {
    assign_value(flag, true, Some(Scope::Global));
  }
  let hold = util::logger::DiagnosticsHold::begin();
  let resource_fatal_before = resource_fatal_latched();
  // (and its terminal output — a class's `\typeout{Warning: Missing \institute}`, an.cls's `\ch@ckobl` — is not the
  // document's: the class's own run of it, the deposit or the replay, writes it once; put back however the run ends)
  let muted = SuppressLogOutputGuard::new(true);
  let depth = get_frame_depth();
  let boxes = box_lists_mark();
  // (the tokens being invoked and the conditionals as they are, put back however the run ends: `StomachMark`)
  let stomach_mark = StomachMark::take();
  // (what an `\insert` in it sets is stashed for after the title page, tex_inserts.rs — printed by it all the same, at
  // the page foot: its text follows the run's, so a store and the label the class prints before it there are printed,
  // as they are inline in Perl, and taken out of the deposit with it, `note_store_handed`)
  let outer_inserts = remove_value("lx_deposit_inserts");
  assign_value(
    "lx_deposit_inserts",
    Stored::VecDigested(Vec::new()),
    Some(Scope::Global),
  );
  let conditionals = if_count();
  let budget = read_budget(budget);
  let result = if isolated {
    reading_from_mouth(Mouth::default(), || {
      with_origin(DefinitionOrigin::File, || digest(tokens))
    })
  } else {
    with_origin(DefinitionOrigin::File, || digest(tokens))
  };
  // (off before anything else reads: closing what the run left open is no part of it)
  let end = budget.end();
  note_check_run_reads(end.reads);
  let over_budget = end.over.then_some(end.reads);
  if over_budget.is_some() {
    set_if_count(conditionals);
  }
  let inserts = take_deposit_inserts();
  let unwound = reading_from_mouth(Mouth::default(), || {
    new_local_box_list();
    while get_frame_depth() > depth {
      let before = get_frame_depth();
      let nobox = lookup_bool("groupNonBoxing");
      if pop_stack_frame(nobox).is_err() || get_frame_depth() >= before {
        break;
      }
    }
    expire_local_box_list();
    Ok(())
  });
  stomach_mark.restore();
  let text = match &result {
    Ok(digested) => Some(
      readers
        .iter()
        .map(|(read, insert_mark)| {
          let mut text = String::new();
          read(digested, &mut text);
          for insert in &inserts {
            text.extend(*insert_mark);
            read(insert, &mut text);
          }
          text
        })
        .collect::<Vec<_>>(),
    ),
    Err(_) => None,
  };
  drop(muted);
  let undone = journal.rollback();
  remove_value("lx_deposit_inserts");
  if let Some(outer) = outer_inserts {
    assign_value("lx_deposit_inserts", outer, Some(Scope::Global));
  }
  for (flag, value) in FLAGS.iter().zip(saved) {
    assign_value(flag, value, Some(Scope::Global));
  }
  if let Some(reads) = over_budget {
    if undone {
      hold.discard();
    } else {
      hold.commit();
      Info!(
        "frontmatter",
        "\\maketitle",
        "A speculative run the title-page check abandoned could not be undone (its groups changed): its diagnostics and its global assignments stay"
      );
    }
    unwound?;
    unwind_box_lists_to(boxes);
    return Ok(Err(SpeculativeRun::OverBudget(reads)));
  }
  if let Err(err) = result {
    // A resource Fatal (the conversion's deadline, its memory budget, a runaway limit) is the document's, and so is
    // one whose run could not be undone. Any other ends only this run, which the document never makes: a value only
    // the sentinels give may raise it (a letter where the class's code expects a number). It is discarded with the
    // run's diagnostics, and the run printed nothing — no store counts as printed by it. A runaway limit (the
    // pushback, a recursion, the open groups) is the run's own, as the real `\maketitle` never runs this
    // code: VisionStyle.cls's title page loops on `\title{X \small Y}`, in pdflatex too (astro-ph0203021; user ruling
    // 2026-10-19).
    if !undone || (resource_fatal_latched() && !resource_fatal_before && !unlatch_runaway_fatal()) {
      hold.commit();
      return Err(err);
    }
    hold.discard();
    unwound?;
    // (and the box lists the failed digestion left open)
    unwind_box_lists_to(boxes);
    Info!(
      "frontmatter",
      "\\maketitle",
      "A speculative run of the class's title page ended in a Fatal error, discarded with it: no store counts as printed by it"
    );
    return Ok(Err(SpeculativeRun::Aborted));
  }
  if undone {
    hold.discard();
  } else {
    hold.commit();
    Info!(
      "frontmatter",
      "\\maketitle",
      "A speculative run of the class's title page could not be undone (its groups changed): its diagnostics and its global assignments stay"
    );
  }
  unwound?;
  Ok(match text {
    Some(texts) if undone => Ok(texts),
    _ => Err(SpeculativeRun::Unavailable),
  })
}

/// The first error `hold` keeps, on one line, for its report's Info (`: undefined:\foo …`); nothing without one. Without
/// `Error:`, which a scan of the log counts (a package's own has it again: `Class foo Error: …`).
fn first_held_error(hold: &util::logger::DiagnosticsHold) -> String {
  let first = hold.held_errors().into_iter().next();
  first.map_or_else(String::new, |error| {
    let error = error
      .trim_start_matches("Error:")
      .replace("Error:", "error");
    s!(
      ": {}",
      error.split_whitespace().collect::<Vec<_>>().join(" ")
    )
  })
}

/// Runs a title-page deposit (`tokens`, [`title_page_deposit_tokens`]) as `\lx@deposit@maketitle` keeps it: what it
/// typesets onto `out` and what its `\insert`s set onto `inserts`, or nothing when it raises an error (the groups,
/// conditionals and box lists it left open then closed). In the replay what it reports is handed back, not written: the
/// block stays whether the replay does or not.
fn run_title_page_deposit(
  tokens: Tokens,
  out: &mut Vec<Digested>,
  inserts: &mut Vec<Digested>,
) -> Result<Option<util::logger::DeferredDiagnostics>> {
  // Both deposits null the title fields, so a `{titlepage}` either lays out
  // builds no `ltx:titlepage` (the `{titlepage}` constructor's `fields`).
  // (`\lx@title@block`'s stands in the replay: its flag and inserts come back after it)
  let in_replay = lookup_bool("lx_depositing_frontmatter_fields");
  let outer_inserts = if in_replay {
    take_deposit_inserts()
  } else {
    Vec::new()
  };
  AssignValue!("lx_depositing_frontmatter_fields" => true, Some(Scope::Global));
  // Speculative like the class-body replay — it runs with the title fields emptied, outside the class's own
  // `\maketitle`, and Perl never runs it — so its diagnostics are held the same way, and a deposit that raises an
  // error is dropped with them: eptcs.cls:114-130's `\@maketitle` prints `\publicationstatus` and
  // `\copyrightholders`, which its `\maketitle` (:73-89) provides just before calling it, so alone it raised
  // "undefined" for page furniture (1309.1271, 1405.5596, 1109.2657).
  let hold = util::logger::DiagnosticsHold::begin();
  let start = TitleRunStart::take();
  // (what an `\insert` in it sets, after it: tex_inserts.rs)
  AssignValue!("lx_deposit_inserts" => Stored::VecDigested(Vec::new()), Some(Scope::Global));
  let deposit = digest(tokens);
  AssignValue!("lx_depositing_frontmatter_fields" => in_replay, Some(Scope::Global));
  let mut deposit_inserts = take_deposit_inserts();
  if in_replay {
    AssignValue!("lx_deposit_inserts" => Stored::VecDigested(outer_inserts), Some(Scope::Global));
  }
  // (a deposit dropped for its errors closes the groups and conditionals it left open, as a runaway's does: psta.cls
  // :1009's `\@maketitle#1` reads its `{}` as the language of `\selectlanguage`, whose garbled `\languagename` and
  // open group spoilt every later caption, 2605.25168)
  let dropped = deposit.is_ok() && hold.errors_raised() > 0;
  let ran_away = start.ends(deposit.is_err(), dropped)?;
  let deposit = match deposit {
    Ok(deposit) => deposit,
    Err(_) if ran_away => Digested::default(),
    Err(err) => {
      hold.commit();
      return Err(err);
    },
  };
  let errors = hold.errors_raised();
  let first = first_held_error(&hold);
  let mut report = None;
  if errors > 0 || ran_away {
    hold.discard();
    deposit_inserts.clear();
    Info!(
      "ignore",
      "\\@maketitle",
      if ran_away {
        s!(
          "The \\@maketitle deposit was dropped: with its title fields in the frontmatter it ran away"
        )
      } else {
        s!(
          "The \\@maketitle deposit was dropped: with its title fields in the frontmatter it raised {errors} error(s){first}"
        )
      }
    );
  } else {
    if in_replay {
      report = hold.defer();
    } else {
      hold.commit();
    }
    // (what its `\insert`s set is kept after it, an empty title page or not: a store it prints there is typeset,
    // `hand_untypeset_stores`)
    if typesets_content(&deposit) || deposit_inserts.iter().any(typesets_content) {
      AssignValue!("lx_title_page_deposit_kept" => true, Some(Scope::Global));
    }
    if typesets_content(&deposit) {
      out.push(deposit);
    }
  }
  inserts.extend(deposit_inserts);
  Ok(report)
}

/// Where a title-page run Perl never makes began (a locked class command's run, replay or deposit: the `\maketitle`
/// deposits, a refused class command's replay, a class `\title` in `{titlepage}`, a storing class command after the
/// seal) — to drop a runaway limit of its own (the pushback, a recursion, the open groups), caught by a binding or not,
/// with the run, as the title-page check drops its own (`speculative_run_read`; user rulings 2026-10-19, 2026-12-18):
/// the document goes on. [`sealed_class_run`] is not one: with no hold or journal its output and assignments are the
/// document's whatever it does, and so is its runaway.
struct TitleRunStart {
  resource_fatal_before: bool,
  depth:                 usize,
  boxes:                 (usize, usize),
  stomach:               StomachMark,
}

impl TitleRunStart {
  fn take() -> Self {
    TitleRunStart {
      resource_fatal_before: resource_fatal_latched(),
      depth:                 get_frame_depth(),
      boxes:                 box_lists_mark(),
      stomach:               StomachMark::take(),
    }
  }

  /// Whether the run raised a runaway limit: then unlatched with its stash (`unlatch_runaway_fatal`) and, when its
  /// `Err` unwound the run (`erred`), the groups, box lists and conditionals it left open closed. Called before the
  /// run's `DiagnosticsHold` is resolved, which must then discard.
  fn ran_away(self, erred: bool) -> Result<bool> { self.ends(erred, false) }

  /// [`TitleRunStart::ran_away`], with what the run left open closed also when it is `dropped` for its errors.
  fn ends(self, erred: bool, dropped: bool) -> Result<bool> {
    let runaway =
      !self.resource_fatal_before && resource_fatal_latched() && unlatch_runaway_fatal();
    if !(runaway && erred) && !dropped {
      self.stomach.keep();
      return Ok(runaway);
    }
    let depth = self.depth;
    let unwound = reading_from_mouth(Mouth::default(), || {
      new_local_box_list();
      while get_frame_depth() > depth {
        let before = get_frame_depth();
        let nobox = lookup_bool("groupNonBoxing");
        if pop_stack_frame(nobox).is_err() || get_frame_depth() >= before {
          break;
        }
      }
      expire_local_box_list();
      Ok(())
    });
    self.stomach.restore();
    unwind_box_lists_to(self.boxes);
    unwound.map(|()| runaway)
  }
}

/// The material the `\insert`s of a title-page run set (`lx_deposit_inserts`, tex_inserts.rs), taken from the state.
fn take_deposit_inserts() -> Vec<Digested> {
  match remove_value("lx_deposit_inserts") {
    Some(Stored::VecDigested(inserts)) => inserts,
    _ => Vec::new(),
  }
}

/// `\ProvidesPackage`/`\ProvidesClass` (latex.ltx:18471-18486): the version is recorded under the REQUESTED name,
/// `\ver@\@currname.\@currext` (`content::provides_request`), not the declared one, and a declared name other than the
/// request is LaTeX's warning: `\usepackage{mywrap}` whose file declares `{foonobinding}` leaves
/// `\@ifpackageloaded{foonobinding}` false. Perl records the declared name (latex_constructs.pool.ltxml:841-850,
/// KNOWN_PERL_ERRORS #1307); with no request at all, so do we.
fn provides_file(declared: Tokens, version_opt: Option<Tokens>, default_ext: &str) -> Result<()> {
  let declared = do_expand(declared)?.to_string();
  let version = protected_xdef_options(version_opt.unwrap_or_default())?;
  let ver_cs = match provides_request() {
    Some((request, ext)) => {
      if declared != request {
        let kind = match ext.as_str() {
          "cls" => "document class",
          "sty" => "package",
          _ => "file",
        };
        Warn!(
          "latex",
          "provides",
          s!("You have requested {kind} `{request}', but the {kind} provides `{declared}'")
        );
      }
      let name = request.rsplit(['/', '\\']).next().unwrap_or(&request);
      T_CS!(s!("\\ver@{name}.{ext}"))
    },
    None => T_CS!(s!("\\ver@{declared}.{default_ext}")),
  };
  DefMacro!(ver_cs, None, version, scope => Some(Scope::Global));
  Ok(())
}
