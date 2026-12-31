use std::sync::LazyLock;

use crate::prelude::*;

// Process-once cached env vars (see WISDOM #56 — getenv hot-path race).
static NODUMP: LazyLock<bool> = LazyLock::new(|| std::env::var_os("LATEXML_NODUMP").is_some());

/// Perl: DefAutoload — define a macro that auto-loads a package on first use.
/// When the command is first invoked, it loads the specified package (via
/// RequirePackage), then re-emits the original CS so it gets re-executed
/// with the proper definition.
///
/// Mirrors Perl `Package.pm` `DefAutoload` (L1081-1100) + `ClearAutoLoad`
/// (L1106-1111): clear the trigger's meaning GLOBALLY before loading, then
/// run the package, then re-emit the original CS. Without the global clear,
/// if the autoload fires from inside a `\begin{X}` group whose env-CS is
/// itself the trigger, the package's bindings install at LOCAL scope on
/// the env's frame and get popped on `\end{X}` — reverting the trigger CS
/// to the autoload closure and re-firing on every subsequent invocation
/// (1.6M+ infinite locked-redefinition loop, observed in 1711.11576 etc).
/// Clearing globally short-circuits the loop: after first fire, the
/// trigger is `Stored::None` globally, so subsequent invocations with no
/// in-scope local binding hit a clean undefined-CS error rather than
/// re-entering the autoload.
///
/// Sandbox math0004154 + amsppt class-route hang at amsfonts.sty
/// (see project_amsppt_cls_dispatcher.md memory) — the original re-entry
/// guard was a `Tokens(vec![])` no-op installed at LOCAL scope before the
/// package load. The Perl-faithful global clear (Stored::None at Global)
/// covers the same re-entry-during-package-load case AND the
/// autoload-from-inside-a-group case.
pub fn def_autoload(cs_name: &str, package: &str) -> Result<()> {
  use latexml_core::{common::store::Stored, definition::ExpansionBody};
  let cs_tok = T_CS!(cs_name);
  // Don't overwrite if already defined
  if IsDefined!(&cs_tok) {
    return Ok(());
  }
  let pkg_name = package.to_string();
  let cs_for_closure = cs_tok;
  def_macro(
    cs_tok,
    None,
    ExpansionBody::Closure(Rc::new(move |_args| {
      // If the target package is *already* loaded, this closure is firing
      // because a separate CS was \let to the autoload trigger BEFORE the
      // package later loaded under a different name (e.g. `\let\varmathbb
      // =\mathbb` while \mathbb is still the autoload trigger; then
      // amssymb → amsfonts loads and \mathbb gets a real def, but
      // \varmathbb still holds the closure). In that case, clearing
      // cs_for_closure (\mathbb) would erase its real definition, and
      // re-emitting \mathbb would land on an undefined CS — producing the
      // spurious `Error:undefined:\mathbb` reported during `\varmathbb{D}`
      // expansion. Witness 2310.13684. Skip the clear+load and just
      // re-emit cs_for_closure, which by now has the real meaning the
      // already-loaded package installed.
      if load_recorded(&s!("{}.sty", pkg_name)) {
        // The re-emit above is only progress when the CS that FIRED this
        // closure is a *different* one that was `\let` to the trigger — the
        // `\varmathbb`/2310.13684 case the comment describes. If the firing CS
        // is `cs_for_closure` ITSELF, then re-emitting it reproduces the exact
        // state we are in and the gullet spins forever, silently: no error is
        // emitted, so `too_many_errors` never caps it and the run grinds to the
        // token limit ~42s later with an empty document.
        //
        // That state is reachable whenever the package's `<pkg>.sty_loaded`
        // value (assigned GLOBALLY) outlives the definitions it installed —
        // e.g. `{\documentclass[...]{sn-jnl}}`, a class loaded inside a group
        // (real LaTeX refuses this outright: "! LaTeX Error: Loading a class or
        // package in a group", latex.ltx `\@fileswithoptions` L18700). The
        // group pops the package's macros but not its loaded-flag, leaving the
        // globally-installed trigger as the only surviving definition.
        // Witness arXiv:2606.21610 (the Overleaf/Springer conditional
        // `\IfFileExists{sn-jnl.cls}{\documentclass…}` template).
        //
        // Recovery: clear the stale trigger globally and re-emit, so the CS
        // resolves as genuinely undefined and takes the ordinary bounded
        // `Error:undefined` path — which is exactly what same-host Perl reports
        // for this input (`Error:undefined:\theoremstyle`, 1.2s).
        if get_current_token() == Some(cs_for_closure) {
          assign_meaning(&cs_for_closure, Stored::None, Some(Scope::Global));
        }
        return Ok(Tokens::new(vec![cs_for_closure]));
      }
      fire_autoload(&cs_for_closure, &pkg_name)?;
      Ok(Tokens::new(vec![cs_for_closure]))
    })),
    None,
  )?;
  // Mark this CS as an autoload trigger so `isDefinableLaTeX` treats
  // `\newcommand{\cs}{…}` as a redefinition of an undefined CS (matching
  // Perl, where the equivalent `DefAutoload` entries live in
  // `OmniBus.cls.ltxml` and only fire when OmniBus is actually loaded —
  // i.e. they don't block user `\newcommand` in normal LaTeX papers).
  // Witness: nucl-th9902037 redefines `\Bbb` via `\newcommand` to a
  // paper-local symbol; without this flag the autoload trigger silently
  // wins, then expands `\Bbb $arg…$` as `\mathbb{$}` and cascades into
  // 62 mode-switch errors. Perl on the same input: 0 errors.
  //
  // Store the PACKAGE NAME (not just a bool) so readers can distinguish an
  // UNFIRED trigger from one whose package has since loaded. Once `<package>`
  // is loaded — explicitly via `\usepackage` (which redefines the trigger CS
  // to the real macro WITHOUT firing this closure) or via the closure firing —
  // the CS is genuinely defined, and `\lx@ifundefined` must report it as such.
  // Witness: `\@ifundefined{align}` after `\usepackage{amsmath}` wrongly
  // returned "undefined" (the stale flag masked the real `\align`), breaking
  // extract.sty's `\begin ` env-existence probe → 90-error cascade on
  // 1611.02736. `.pool` triggers keep the bool form (no `<pkg>.sty_loaded`).
  mark_autoload_trigger(&cs_tok, package);
  Ok(())
}

/// Record `cs`, now holding its trigger definition, as an unfired autoload trigger of the `.sty` `package`: the
/// `:autoload` flag and the `:autoload_trigger` snapshot [`def_autoload`] explains, read by `\@ifundefined`,
/// `\newcommand` and [`unfired_autoload_package`].
pub fn mark_autoload_trigger(cs: &Token, package: &str) {
  use latexml_core::common::store::Stored;
  let cs_name = cs.to_string();
  assign_value(
    &s!("{cs_name}:autoload"),
    Stored::String(pin(package)),
    Some(Scope::Global),
  );
  // Also snapshot the trigger's own definition identity. The `:autoload`
  // flag alone goes STALE when something other than the package load
  // redefines the CS — the KERNEL DUMP does exactly that for
  // `\ProvidesExplPackage`/`\ProvidesExplClass`/`\ExplSyntaxOn` (defined
  // both here pre-dump as triggers and by latex.ltx itself). Readers
  // (`\lx@ifundefined`) treat the CS as an unfired trigger only while it
  // still HOLDS this definition (Rc identity), so a dump-provided real
  // definition reads as DEFINED. Witness: updatemarks-nums.sty's
  // `\@ifundefined{ProvidesExplPackage}{\RequirePackage{expl3}}` (a
  // single-branch call) wrongly took the "undefined" branch and swallowed
  // the following `\ProvidesExplPackage` as the phantom second branch —
  // expl3 catcodes never turned on, 89 cascade errors (21-doc
  // `unexpected:_` cluster).
  if let Some(trigger_meaning) = lookup_meaning(cs) {
    assign_value(
      &s!("{cs_name}:autoload_trigger"),
      trigger_meaning,
      Some(Scope::Global),
    );
  }
}

/// Perl's `DefAutoload($cs, $defnfile)` (Package.pm:1086-1107): `defnfile` is `name.pool`, `name.sty` or `name.cls`
/// (an `.ltxml` suffix dropped), loaded by its type when `cs` is first used; nothing when it is already loaded or `cs`
/// defined. Any other file name Warns (Perl's own branch dies calling an undefined `Warning`: KNOWN_PERL_ERRORS #1247).
pub fn def_autoload_file(cs: &Token, defnfile: &str) -> Result<()> {
  use latexml_core::binding::content::load_class;
  let csname = cs.to_string();
  let defnfile = defnfile.strip_suffix(".ltxml").unwrap_or(defnfile);
  let Some((name, kind)) = defnfile
    .rsplit_once('.')
    .filter(|(_, kind)| matches!(*kind, "pool" | "sty" | "cls"))
  else {
    Warn!(
      "unexpected",
      defnfile,
      format!("Don't know how to autoload {csname} from {defnfile}")
    );
    return Ok(());
  };
  if load_recorded(&s!("{name}.{kind}")) || load_recorded(&s!("{name}.{kind}.ltxml")) {
    return Ok(());
  }
  match kind {
    "sty" => def_autoload(&csname, name),
    "pool" => def_autoload_pool(&csname, name),
    _ => {
      let name = name.to_string();
      def_autoload_with(&csname, move || {
        load_class(&name, Vec::new(), Tokens::default())
      })
    },
  }
}

/// Fire the autoload trigger `cs` of `package` (`def_autoload`): the trigger cleared, the package loaded.
pub fn fire_autoload(cs: &Token, package: &str) -> Result<()> {
  use latexml_core::common::store::Stored;
  // Perl `ClearAutoLoad` — assign_internal('meaning', $trigger => undef,
  // 'global'). Removes the autoload trigger globally.
  assign_meaning(cs, Stored::None, Some(Scope::Global));

  // Snapshot the calling frame's MEANING keys before the package load.
  // Anything new the package installs at the calling frame is then
  // hoisted to GLOBAL so it survives `\end{X}`'s pop_frame.
  //
  // Without this, autoload-triggered package loads from inside a body
  // group (e.g. amsmath autoload via `\subequations` inside an
  // environment group at depth>=1) install ALL of the package's CSes
  // at the calling frame; those CSes vanish when the group exits, so
  // a sibling autoload trigger (e.g. `\align` later in the body)
  // fires, finds no real binding, and clears+re-emits → undefined CS
  // → 10000-error MaxLimit cascade. Observed in 1711.11576 + cluster.
  //
  // The single-trigger `let_i(\trigger, \trigger, Global)` from the
  // earlier round-17 fix is subsumed by the delta-hoist (since the
  // trigger CS is itself a meaning-key newly-installed by the package
  // load). (1711.11576: cleanly converts post-fix.)
  let pre_keys = snapshot_top_frame_keys();
  require_package(package, RequireOptions::default())?;
  hoist_top_frame_package_load(pre_keys);
  Ok(())
}

/// The package of `cs` while it is an unfired `def_autoload` trigger of a `.sty`: it still holds the trigger's
/// definition and the package has not loaded.
pub fn unfired_autoload_package(cs: &Token) -> Option<String> {
  use latexml_core::common::store::Stored;
  if !cs.get_catcode().is_active_or_cs() {
    return None;
  }
  let name = cs.to_string();
  let Some(Stored::String(package)) = lookup_value(&s!("{name}:autoload")) else {
    return None;
  };
  let package = with(package, |p| p.to_string());
  if load_recorded(&s!("{package}.sty")) {
    return None;
  }
  let holds_trigger = match lookup_value(&s!("{name}:autoload_trigger")) {
    Some(Stored::Expandable(trigger)) => {
      matches!(lookup_meaning(cs), Some(Stored::Expandable(current)) if Rc::ptr_eq(&current, &trigger))
    },
    _ => false,
  };
  holds_trigger.then_some(package)
}

/// Fire `cs` now if it is an unfired autoload trigger ([`unfired_autoload_package`]): its own closure loads the
/// package, and the `cs` it hands back to be re-read is dropped, for the caller reads `cs` anew. `\begin` fires an
/// environment's trigger first, so its hooks run once, with the package loaded, as in TeX where the class had loaded it.
pub fn fire_unfired_autoload(cs: &Token) -> Result<bool> {
  // probe-only: a name never made a trigger has no interned key (`\begin` asks for every environment)
  if cs.with_cs_name(|name| get(format!("{name}:autoload")).is_none())
    || unfired_autoload_package(cs).is_none()
  {
    return Ok(false);
  }
  let Some(trigger) = lookup_expandable(cs, None)? else {
    return Ok(false);
  };
  let _current = local_current_token_guard(*cs);
  trigger.invoke(false)?;
  Ok(true)
}

/// Variant of `def_autoload` that loads a `.pool` (engine-level
/// definitions file) instead of a `.sty` package. Mirrors Perl's
/// `DefAutoload($trigger, '<Pool>.pool.ltxml')` form used by TeX.pool
/// to lazy-load AmSTeX.pool on amstex-style triggers.
fn def_autoload_pool(cs_name: &str, pool: &str) -> Result<()> {
  let pool_name = pool.to_string();
  def_autoload_with(cs_name, move || {
    input_definitions(&pool_name, InputDefinitionOptions {
      extension: Some(Cow::Borrowed("pool")),
      ..InputDefinitionOptions::default()
    })
  })
}

/// The trigger of a `.pool` or `.cls` autoload: `load` runs on first use, the trigger cleared, then `cs` re-read.
fn def_autoload_with(cs_name: &str, load: impl Fn() -> Result<()> + 'static) -> Result<()> {
  use latexml_core::{common::store::Stored, definition::ExpansionBody};
  let cs_tok = T_CS!(cs_name);
  if IsDefined!(&cs_tok) {
    return Ok(());
  }
  let cs_for_closure = cs_tok;
  def_macro(
    cs_tok,
    None,
    ExpansionBody::Closure(Rc::new(move |_args| {
      assign_meaning(&cs_for_closure, Stored::None, Some(Scope::Global));
      let pre_keys = snapshot_top_frame_keys();
      load()?;
      hoist_top_frame_package_load(pre_keys);
      Ok(Tokens::new(vec![cs_for_closure]))
    })),
    None,
  )?;
  assign_value(
    &s!("{cs_name}:autoload"),
    Stored::Bool(true),
    Some(Scope::Global),
  );
  Ok(())
}

/// Perl `FindFile($format._dump, ...)` parity for the plain dump.
/// Delegates to [`crate::plain_dump::plain_dump_available`], which
/// consults env overrides, the exe-relative install layout, the
/// dev-tree path, and the embedded fallback.
fn plain_dump_available() -> bool { crate::plain_dump::plain_dump_available() }

LoadDefinitions!({
  // port of TeX.pool.ltxml
  // commit 4cd73e7584c5f0422293ba38f9b757332584afec
  // Author: Bruce Miller <nebconinc@gmail.com>
  // Date:   Thu May 9 13:19:32 2024 -0400

  // Perl TeX.pool.ltxml L22: LoadPool('Base'); — loads the entire
  // Base subsystem (schemas, parameter types, utilities, XMath,
  // TeX_*, eTeX, pdfTeX, Base_Deprecated). Rust mirrors this with
  // a single call to the `base` LoadDefinitions module so the same
  // pool is reusable from `ini_tex.rs` for dump-build (which
  // needs ONLY Base.pool, not the autoload triggers below).
  InnerPool!(base);

  //%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
  // Pre-LoadFormat content. In Perl TeX.pool.ltxml these are AFTER
  // `LoadFormat('plain')` (lines 33-65), but Rust must define them
  // BEFORE the dump-write snapshot — otherwise they pollute
  // plain.dump.txt with autoload triggers that Perl's
  // plain_dump.pool.ltxml does NOT contain. Functionally equivalent:
  // by engine init's end, all these are in state regardless of order.
  //======================================================================

  Let!("\\protect", "\\relax");

  // Perl TeX.pool.ltxml L33-56: autoload triggers for LaTeX, expl3, AmSTeX.
  //
  // This list is a straight port of the Perl source — do not grow it. A
  // curated list is incomplete by construction, and the CSes it misses are
  // handled generally by `latex_kernel::autoload_latex_kernel` (registered
  // below), which loads the format for ANY undefined CS the ambient kernel
  // dump defines (with no dump, for the first one). Two Rust-only accretions that used to live here,
  // `\UseRawInputEncoding` (witness 2403.19280) and `\DocumentMetadata`
  // (witness 2305.08034), were retired into that mechanism. What the eager
  // triggers still buy over it: they fire on a legitimate *use*, before any
  // error is raised, and without consulting the dump.
  //
  // A plain TeX document holds them undefined, so generic-format probes see plain TeX; a use loads the format
  // through `latex_kernel::autoload_latex_kernel` (OXIDIZED_DESIGN_DIVERGENCES #536).
  for ltxtrigger in &crate::latex_kernel::LATEX_TRIGGERS {
    if plain_tex_document() {
      continue;
    }
    DefMacro!(T_CS!(ltxtrigger), None, {
      Tokens!(T_CS!("\\@load@latex@pool"), T_CS!(ltxtrigger))
    });
  }
  DefPrimitive!("\\@load@latex@pool", {
    crate::latex_kernel::load_latex_pool()?;
  });
  // Arm the general safety net: any undefined CS that the ambient kernel dump
  // defines (with no dump, the first undefined CS) loads the format and retries,
  // instead of becoming `<ltx:ERROR/>`.
  // See `latex_kernel` for the oracle's rationale and the no-dump branch.
  binding::kernel_autoload::set_hook(crate::latex_kernel::autoload_latex_kernel);
  binding::kernel_autoload::set_refused_environment_hook(
    crate::frontmatter_stores::refused_environment_definition,
  );

  // Perl TeX.pool.ltxml L42-48: expl3 triggers
  for ltx3trigger in [
    "\\ExplSyntaxOn",
    "\\ProvidesExplClass",
    "\\ProvidesExplPackage",
    // Missing from Perl TeX.pool.ltxml L42-48 too: an expl3 FILE loaded
    // before any package/class trigger (e.g. `\input{x}` of an
    // ProvidesExplFile source) must also pull expl3.
    "\\ProvidesExplFile",
  ] {
    def_autoload(ltx3trigger, "expl3")?;
  }

  // OmniBus autoloads (Perl: OmniBus.cls.ltxml DefAutoload entries)
  def_autoload("\\mathfrak", "amsfonts")?;
  def_autoload("\\mathbb", "amsfonts")?;
  def_autoload("\\Bbb", "amsfonts")?;
  def_autoload("\\theoremstyle", "amsthm")?;
  def_autoload("\\numberwithin", "amsmath")?;
  def_autoload("\\align", "amsmath")?;
  def_autoload("\\subequations", "amsmath")?;
  def_autoload("\\multline", "amsmath")?;
  def_autoload("\\curraddr", "ams_support")?;
  // NOT `\subjclass`: it is amsart-only in LaTeX and packages probe it to
  // detect an AMS class (projlib-author.sty:38 `\cs_if_exist:NT \subjclass
  // {\endinput}`) — an ambient autoload stub answered "defined" and the
  // probe aborted the package (homework: `\projlib_author_if_content_empty:nT`
  // undefined). Guard: `perfect_kernel_batch54::autoload_stubs_do_not_satisfy_class_probes`.

  // LaTeX2HTML-era papers use the html.sty CSes without an explicit
  // `\usepackage{html}` because in the original LaTeX2HTML toolchain
  // those CSes were part of the implicit "html-on-load" expectation.
  // Auto-load `html.sty` (our binding maps these to hyperref equivalents)
  // when any of these triggers is referenced. Driver:
  // arxiv-examples/2108.04969 (uses `\htmladdnormallink{...}{...}` without
  // loading html.sty).
  def_autoload("\\htmladdnormallink", "html")?;
  def_autoload("\\htmladdnormallinkfoot", "html")?;
  def_autoload("\\htmladdimg", "html")?;
  def_autoload("\\latextohtml", "html")?;
  def_autoload("\\externalref", "html")?;
  def_autoload("\\externalcite", "html")?;
  def_autoload("\\htmlref", "html")?;
  def_autoload("\\htmlurl", "html")?;
  def_autoload("\\latexonly", "html")?;

  // Perl TeX.pool.ltxml L50-56: AmSTeX-pool autoload triggers. When any
  // of these CSes is invoked in plain-TeX-with-AmSTeX style (or before
  // `\documentstyle{amsppt}` arrives — see e.g. math/9610224's
  // `\NoBlackBoxes\documentstyle{amsppt}` ordering), Perl auto-loads
  // `AmSTeX.pool.ltxml` first. Without this, our Rust port emitted
  // `Error:undefined:\NoBlackBoxes` because the AmSTeX pool hadn't
  // been loaded yet.
  for amstrigger in [
    "\\BlackBoxes",
    "\\NoBlackBoxes",
    "\\TagsAsMath",
    "\\TagsAsText",
    "\\TagsOnLeft",
    "\\TagsOnRight",
    "\\CenteredTagsOnSplits",
    "\\TopOrBottomTagsOnSplits",
    "\\LimitsOnInts",
    "\\NoLimitsOnInts",
    "\\LimitsOnNames",
    "\\NoLimitsOnNames",
    "\\LimitsOnSums",
    "\\NoLimitsOnSums",
    "\\loadbold",
    "\\loadeufb",
    "\\loadeufm",
    "\\loadeurb",
    "\\loadeurm",
    "\\loadeusb",
    "\\loadeusm",
    "\\loadmathfont",
    "\\loadmsam",
    "\\loadmsbm",
  ] {
    def_autoload_pool(amstrigger, "AmSTeX")?;
  }

  // File bookkeeping. Perl's TeX.pool defines NONE of `\@pushfilename` /
  // `\@popfilename`: before the LaTeX format arrives, package loads push and pop
  // with LaTeXML's own `\lx@pushfilename` / `\lx@popfilename` (Package.pm:2578
  // `$pushpop` is false), and latex.ltx's hook-label-aware pair (L18363/L18375)
  // takes over with the dump. A Rust-only `\@pushfilename` alias here made
  // `$pushpop` true from the start, so a load that itself brought in the format
  // (a `--preload` package, expl3's `LoadPool!("LaTeX")`) pushed WITHOUT a hook
  // label and popped WITH the dump's `\__hook_curr_name_pop:` → "Extra
  // \PopDefaultHookLabel" twice on every `[luatex]` run. `\@p@pfilename` and the
  // stack stay (latex.ltx overwrites them). Guard:
  // `perfect_kernel_batch56::preload_that_pulls_in_the_format_pops_with_the_native_stack`.
  DefMacro!(
    "\\@p@pfilename {}{}{} Until:\\@nil",
    r"\gdef\@currname{#1}%
      \gdef\@currext{#2}%
      \catcode`\@#3\relax
      \gdef\@currnamestack{#4}"
  );
  DefMacro!(T_CS!("\\@currnamestack"), None, Tokens!());
  Let!("\\@currname", "\\lx@empty");
  Let!("\\@currext", "\\lx@empty");

  // Early stubs needed by ProcessOptions/DeclareOption before LaTeX.pool loads
  if !IsDefined!(&T_CS!("\\@unknownoptionerror")) {
    DefPrimitive!("\\@unknownoptionerror", {});
  }
  if !IsDefined!(&T_CS!("\\OptionNotUsed")) {
    DefPrimitive!("\\OptionNotUsed", {});
  }
  // No `\AtBeginDocument` here: generic files tell LaTeX from plain by it (babel.def:43, hyphen.cfg:44), and Perl's
  // TeX.pool has none. Witnesses (`\input plainenc`): 1412.7992, 1403.2253, 1810.11005, 1211.2009, 1601.05984,
  // 1701.08017, 1905.01439, 2111.08613.
  if !IsDefined!(&T_CS!("\\@addtofilelist")) {
    def_macro_noop("\\@addtofilelist{}")?;
  }

  // Perl: LoadFormat('plain') — Package.pm L2734-2752. Mutually
  // exclusive dump-or-base path (see strict-Perl LoadFormat parity).
  InnerPool!(plain_bootstrap); // Perl: plain_bootstrap.pool.ltxml

  // In `--init=plain.tex` (dump-build) mode, stop after plain_bootstrap.
  // The whole point is to take a snapshot at this point, then digest raw
  // plain.tex against it — pre-loading plain_dump / plain_base /
  // plain_constructs would pollute the snapshot and silence the diff for
  // every register/macro plain.tex defines (e.g. `\countdef\allocationnumber=21`
  // → `Stored::Register{address:"\count21"}` then identical to itself).
  // `bin/latexml_oxide.rs` calls `dump_paths::set_ini_mode()` BEFORE
  // `prepare_session`, so this branch fires before tex.rs runs in init mode.
  // Mirrors Perl `Core.pm::iniTeX` default `mode='Base'`, which loads only
  // `Base.pool` (no LoadFormat) before `DumpFile`.
  if !crate::dump_paths::ini_mode() && !crate::dump_paths::building_format() {
    // Perl `LoadFormat('plain')` strict split (mirrors latex.rs):
    //   if dump available: bootstrap → dump → constructs (NO base)
    //   else:              bootstrap → base → constructs (NO dump)
    if !*NODUMP && plain_dump_available() {
      InnerPool!(plain_dump); // runtime loader for resources/dumps/plain.dump.txt
    } else {
      // Degraded raw-load path — surface the missing dump loudly (shared
      // one-shot banner with latex.rs). See dump_paths::warn_degraded_no_dump.
      if !*NODUMP {
        crate::dump_paths::warn_degraded_no_dump();
      }
      InnerPool!(plain_base); // Perl: plain_base.pool.ltxml
    }
    InnerPool!(plain_constructs); // Perl: plain_constructs.pool.ltxml → math_common

    // Symmetric with latex.rs: any PA/MPA let-aliases whose target wasn't
    // defined at dump-load time were queued; flush them now that
    // plain_constructs has run.
    let (applied, skipped) = dump_reader::flush_deferred_aliases();
    if applied + skipped > 0 {
      Info!(
        "plain_dump",
        "deferred",
        s!("deferred aliases: {} applied, {} skipped", applied, skipped)
      );
    }
  }

  //======================================================================
  // After all other rewrites have acted, a little cleanup
  // [This suggests that it should be (one of) the LAST (math) rewrite applied?
  // Do we need to define it last?]
  // DefRewrite(xpath => 'descendant-or-self::ltx:XMWrap[count(child::*)=1]',
  //   replace => sub { my ($document, $wrap) = @_;
  //     if (my $node = $document->getFirstChildElement($wrap)) {
  //       # Copy attributes but NOT internal ones,
  //       # NOR xml:id, else we get clashes
  //       foreach my $attribute ($wrap->attributes) {
  //         if ($attribute->nodeType == XML_ATTRIBUTE_NODE) {
  //           my $attr = $document->getNodeQName($attribute);
  //           $document->setAttribute($node, $attr => $attribute->getValue)
  //             unless ($attr eq 'xml:id') || $attr =~ /^_/;
  //           if    ($attr =~ /^_/) { }
  //           elsif ($attr eq 'xml:id') {
  //             my $id = $attribute->getValue;
  //             if (my $previd = $node->getAttribute('xml:id')) {    # Keep original id
  //                   # but swap any references to the one on the wrapper!
  //               foreach my $ref ($document->findnodes("//*[\@idref='$id']")) {
  //                 $ref->setAttribute(idref => $previd); }
  //               $wrap->removeAttribute('xml"id');
  //               $document->unRecordID($id); }
  //             else {
  //               $wrap->removeAttribute('xml:id');
  //               $document->unRecordID($id);
  //               $document->setAttribute($node, 'xml:id' => $id); } }
  //           else {
  //             $document->setAttribute($node, $attr => $attribute->getValue); } } }
  //       # But keep $node's font from being overwritten.
  //       $document->setNodeFont($wrap, $document->getNodeFont($node));
  //       ## WHY THIS????
  //       $document->getNode->appendChild($node);
  // } });
});
