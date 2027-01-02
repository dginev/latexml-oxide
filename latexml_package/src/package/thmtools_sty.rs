use latexml_core::binding::counter::dialect::{counter_for_type, register_counter_alias};

use crate::{
  engine::{
    latex_constructs::*,
    latex_constructs_rust_only::{defined_name, spaces_as_read},
  },
  prelude::*,
};

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: thmtools.sty.ltxml

  // thmtools.sty:26-41 passes its case options to thm-kv, whose `\thmt@modifycase` (thm-kv.sty:30-42, `uppercase`
  // by default) prefixes the environment name when `\declaretheorem` gives no `name=` (thm-kv.sty:359
  // `\thmt@setthmname{\thmt@modifycase #1}`): `\MakeUppercase` takes only the first token, so `{defn}` is
  // headed "Defn". This binding stands in for thm-kv's `\declaretheorem`, so it declares the options here.
  RawTeX!(r"\gdef\thmt@modifycase{\protect\MakeUppercase}");
  // thmtools.sty:29-30, thm-restate.sty:27-28 (which loads this first), thm-kv.sty:27-28, thm-autoref.sty:29-30: the
  // package's spellings, in the `\renewcommand\thmt@autorefsetup{\@xa\def…}` papers paste into the preamble since 2026
  // (2607.12120, 2608.19123, 2611.37493; KNOWN_PERL_ERRORS #1534).
  RawTeX!(r"\let\@xa\expandafter\let\@nx\noexpand");
  DeclareOption!("lowercase", r"\gdef\thmt@modifycase{\protect\MakeLowercase}");
  DeclareOption!("uppercase", r"\gdef\thmt@modifycase{\protect\MakeUppercase}");
  DeclareOption!("anycase", r"\gdef\thmt@modifycase{}");
  DeclareOption!("debug", None);
  ProcessOptions!();

  // Dependencies: raw TeX sub-packages (thm-kv.sty, thm-restate.sty) expect
  // kvsetkeys and keyval to be loaded. The raw thmtools.sty loads these via
  // thm-kv.sty, but our binding replaces raw thmtools.sty so the chain breaks.
  RequirePackage!("keyval");
  RequirePackage!("kvsetkeys");
  // Real thmtools.sty L47-49 does `\RequirePackage{thm-patch, thm-kv,
  // thm-restate}`, so `\usepackage{thmtools}` alone provides the
  // `restatable` environment via thm-restate.sty. Mirror that dependency
  // so we don't have to (and must NOT) define `restatable` ourselves —
  // see the note below where the native DefEnvironment was removed.
  RequirePackage!("thm-restate");
  // thm-patch.sty (the first of those three), which this binding stands in for: its hook commands
  // `\addtotheorem{pre,post}{head,foot}hook[<env>]{<code>}` (thm-patch.sty:164-176) gather code into
  // `\thmt@<env>@<point>hook`, which its wrapper of each theorem runs around the head and the end
  // (thm-patch.sty:33-62, 130-142). The raw file re-wraps `\newtheorem` and every theorem with parseargs, over the native
  // theorems here, so the native theorem runs the hooks gathered here (latex_constructs `theorem_hooks`): the head
  // hooks after its head, inside it, the foot hooks before its end code. Papers write `\addtotheorempostheadhook[thm]{\crefalias{thmlisti}{thm}}`
  // so an `enumerate` item in a theorem is referenced as the theorem's (49 amsart and 20 article papers in run 353 with
  // the command undefined, Perl's binding lacks it too, KNOWN_PERL_ERRORS #695; witnesses 1710.06939, 1712.09887,
  // 1801.10129). The `generic` hooks (no `[<env>]`) run in every theorem; thm-patch.sty:146-149's generic pre-head hook
  // steps a dummy counter for its own references, left out here.
  RawTeX!(r"\providecommand\g@prependto@macro[2]{\begingroup\toks@\expandafter{#1}\toks\tw@{#2}%
\xdef#1{\the\toks\tw@\the\toks@}\endgroup}
\def\thmt@generic@preheadhook{}\def\thmt@generic@postheadhook{}
\def\thmt@generic@prefoothook{}\def\thmt@generic@postfoothook{}
\def\thmt@hookenv#1{\@ifundefined{thmt@#1@preheadhook}{%
\global\@namedef{thmt@#1@preheadhook}{}\global\@namedef{thmt@#1@postheadhook}{}%
\global\@namedef{thmt@#1@prefoothook}{}\global\@namedef{thmt@#1@postfoothook}{}}{}}
\newcommand\addtotheorempreheadhook[1][generic]{\thmt@hookenv{#1}%
\expandafter\g@addto@macro\csname thmt@#1@preheadhook\endcsname}
\newcommand\addtotheorempostheadhook[1][generic]{\thmt@hookenv{#1}%
\expandafter\g@addto@macro\csname thmt@#1@postheadhook\endcsname}
\newcommand\addtotheoremprefoothook[1][generic]{\thmt@hookenv{#1}%
\expandafter\g@prependto@macro\csname thmt@#1@prefoothook\endcsname}
\newcommand\addtotheorempostfoothook[1][generic]{\thmt@hookenv{#1}%
\expandafter\g@prependto@macro\csname thmt@#1@postfoothook\endcsname}");
  // thm-patch.sty:178-217: when amsthm's `proof` exists at this point (`\ifx\proof\endproof\else`), thm-patch wraps
  // it too, running only the `[proof]` hooks (its generic-hook calls there are commented out): the head hooks around
  // the head, the pre-foot hook before the end code, the post-foot hook after it. The binding's `proof` (amsthm_sty.rs
  // `\@proof`, `\end@proof`) runs them under this flag: the head hooks after its title, inside it; the pre-foot hook
  // before the QED mark; the post-foot hook after the proof closes. A proof defined after thmtools is not wrapped.
  if has_meaning(&T_CS!("\\proof")) {
    RawTeX!(r"\def\thmt@proof@preheadhook{}\def\thmt@proof@postheadhook{}
\def\thmt@proof@prefoothook{}\def\thmt@proof@postfoothook{}");
    AssignValue!("thmt@proof@hooks" => true, Some(Scope::Global));
    // (:182, :205: the two it wraps, which a paper restores: 2501.00265)
    RawTeX!(r"\let\thmt@original@proof\proof\let\thmt@original@endproof\endproof");
  }
  // This binding is thm-patch: a later `\usepackage{thm-patch}` (or thm-listof's, thm-autoref's) must not read the raw
  // file over it, whose `\newcommand\addtotheorem…hook` collide with the ones above and whose parseargs wrappers
  // replace the native theorems.
  mark_loaded("thm-patch.sty");
  // thm-patch.sty:66-67, at its load: the `\newtheorem` in force then (the kernel's, amsthm's, ntheorem's), which this
  // binding keeps native (witness 2110.06326, whose prelude.sty calls it; Perl's binding lacks it too, KPE #1392).
  // It runs no predefinition, so it keeps no `\thmt@original@<env>` and does not expand the theorem's name.
  RawTeX!(r"\let\lx@thmt@original@newtheorem\newtheorem
\def\thmt@original@newtheorem{\def\lx@thmt@keep@original{\let\lx@thmt@keep@original\lx@thmt@keep@@original}%
  \lx@thmt@original@newtheorem}\let\thmt@theoremdefiner\thmt@original@newtheorem");
  // thm-kv.sty:331: `\declaretheorem`'s definer; :311-326: after each theorem the style is `\thmt@outerstyle` again,
  // `plain` until a `\theoremstyle` given after this point (one given before it, acmart's, serves one theorem).
  RawTeX!(r"\let\thmt@newtheorem\newtheorem
\@ifundefined{theoremstyle}{\def\thmt@setstyle#1{\@ifundefined{theoremstyle}{}{\theoremstyle{#1}}}}{%
\let\thmt@originalthmstyle\theoremstyle\def\thmt@outerstyle{plain}\def\thmt@setstyle#1{\thmt@originalthmstyle{#1}}%
\renewcommand\theoremstyle[1]{\def\thmt@outerstyle{#1}\thmt@originalthmstyle{#1}}%
\def\thmt@newtheorem@postdefinition{\thmt@originalthmstyle{\thmt@outerstyle}}}");
  // thmtools.sty:47-49 loads thm-kv, thm-autoref and thm-listof too, which this binding stands in for
  // (`\declaretheorem`, `\declaretheoremstyle`; a theorem's autoref name; `\listoftheorems`): a later
  // `\usepackage{thm-autoref}` is a no-op, where the raw file extends thm-patch's `\thmt@newtheorem@predefinition`,
  // never defined here (witnesses 2308.15546, 2206.04091, 2009.07990).
  mark_loaded("thm-kv.sty");
  mark_loaded("thm-autoref.sty");
  mark_loaded("thm-listof.sty");
  // thm-autoref.sty:31-44, aliasctr.sty:54-79: a theorem is `\autoref`-named by its heading, and a sibling's `\c@`,
  // `\the`, `\theH`, `\p@`, `\cl@` are aliased (OXIDIZED_DESIGN_DIVERGENCES #1174; witness 2009.11843).
  mark_loaded("aliasctr.sty");
  DefPrimitive!("\\lx@thmt@counteralias@register{}{}", sub[(alias, base)] {
    register_counter_alias(&Expand!(alias).to_string(), &Expand!(base).to_string());
  });
  // A sibling with no `\c@` is aliasctr's `\@nocounterr` Error, and `\@othm`'s again, the theorem left undefined;
  // here the theorem is still declared (`define_new_theorem`, which warns itself for a sibling that shares a counter),
  // so a Warning (2107.02579: `numberlike=theo`, whose `\newcounter{theo}` is in the paper's jmlr2e.sty copy, which
  // the binding does not read).
  DefPrimitive!("\\lx@thmt@nocounter{}{}", sub[(alias, base)] {
    let (alias, base) = (Expand!(alias).to_string(), Expand!(base).to_string());
    if counter_for_type(&base) == base {
      Warn!("undefined", &base, s!("No counter '{base}' defined; {alias} shares no counter with it"));
    }
  });
  // thm-patch.sty:28-30, set by `thmt_newtheorem_predefinition` (1804.10849's `\thmt@mklistcmd` tests `\ifthmt@isstarred`).
  RawTeX!(r"\newif\ifthmt@isstarred\newif\ifthmt@hassibling\newif\ifthmt@hasparent
\def\@counteralias#1#2{{\def\@@gletover##1##2{\expandafter\global\expandafter\let\csname ##1\expandafter\endcsname
\csname ##2\endcsname}\@ifundefined{c@#2}{\@nocounterr{#2}}{\expandafter\@ifdefinable\csname c@#1\endcsname{%
\@@gletover{c@#1}{c@#2}\@@gletover{the#1}{the#2}\@@gletover{theH#1}{theH#2}\@@gletover{p@#1}{p@#2}%
\expandafter\global\expandafter\def\csname cl@#1\expandafter\endcsname\expandafter{\csname cl@#2\endcsname}%
\lx@thmt@counteralias@register{#1}{#2}}}}}
\def\thmt@autorefsetup{\expandafter\def\csname\thmt@envname autorefname\expandafter\endcsname\expandafter{\thmt@thmname}%
\ifthmt@hassibling\@ifundefined{c@\thmt@sibling}{\lx@thmt@nocounter{\thmt@envname}{\thmt@sibling}}%
{\@counteralias{\thmt@envname}{\thmt@sibling}}\fi}");
  // thm-autoref.sty:60-95 `\Autoref*?{label}`: `\autoref` naming a theorem by its `Refname=` (`\<env>Autorefname`), and
  // as `\autoref` does where the target's type has none (`\HyRef@Testreftype`); one defined before is kept. Its text
  // is a tag of its own (`autorefcap`, hyperref_sty `autoref_tag`), held as the autoref name's is. Witnesses
  // 1611.06061, 1405.2249.
  if !has_meaning(&T_CS!("\\Autoref")) {
    DefConstructor!("\\Autoref OptionalMatch:* Semiverbatim",
      "<ltx:ref ?#1(class='ltx_refmacro_autoref ltx_nolink')(class='ltx_refmacro_autoref') \
       show='autorefcap|autoref' labelref='#label' _force_font='true'/>",
      enter_horizontal => true,
      properties => sub[args] {
        Ok(stored_map!("label" => clean_label(&args[1].as_ref().unwrap().to_string(), None).to_string()))
      });
  }
  DefMacro!("\\lx@Autorefnum@@{}", sub[(ttype)] {
    hyperref_sty::autoref_tag(&ttype.unwrap().to_string(), true)
  });
  AssignMapping!("type_tag_formatter", "autorefcap" => "\\lx@Autorefnum@@");
  AssignMapping!("type_tag_deferred", "autorefcap" => true);

  // Internal registers and macros needed by thm-restate.sty, which loads as raw TeX and expects these from thmtools
  // internals.
  DefRegister!("\\thmt@toks" => RegisterValue::Tokens(Tokens!()));
  DefMacro!("\\thmt@thmuse@families", "thm@track@keys");
  def_macro_noop("\\thmt@mkignoringkeyhandler{}")?;
  def_macro_noop("\\thmt@thmuse@iskvtrue")?;
  // thm-kv.sty:434-437: a theorem's optional argument may be thmtools' keys — `label=`, `name=`, `continues=` — which
  // the native theorem reads (latex_constructs `thmtools_use_keys`); `\thmcontinues` (:503-509) is the note
  // `continues=` gives, as the package provides it.
  AssignValue!("thmtools_thmuse_keys" => true, Some(Scope::Global));
  RawTeX!(r"\providecommand\thmcontinues[1]{\ifcsname hyperref\endcsname\hyperref[#1]{continuing}\else
continuing\fi\ from p.\,\pageref{#1}}");

  // Set savable theorem parameters
  set_savable_theorem_parameters(vec![
    "\\thm@bodyfont", "\\thm@headfont", "\\thm@notefont",
    "\\thm@bodyfont", "\\thm@headpunct",
    "\\thm@styling", "\\thm@headstyling",
    // (argument 9 of a `\newtheoremstyle`, which Perl's list lacks, thmtools.sty.ltxml:48: 2603.29809, 2412.17159)
    "\\thm@headformatter",
  ]);
  // thm-amsthm.sty:89-94, the head formats with a name; a number in the margin stands before the name.
  RawTeX!(r"\def\thmt@headstyle@swapnumber{\NUMBER\ \NAME\NOTE}\let\thmt@headstyle@margin\thmt@headstyle@swapnumber
\def\thmt@embrace#1#2(#3){#1#3#2}");

  // \declaretheorem [keyvals] {name, ...} [keyvals]: thm-kv.sty:333-348 reads a trailing optional argument too and
  // declares each name of the comma list (`\@for`, spaces stripped) with the options `#1,#3`. Perl
  // (thmtools.sty.ltxml) takes one name and no trailing options, so `\declaretheorem{corollary, lemma,
  // proposition}[sibling=theorem]` declared one environment "corollary, lemma, proposition" and left `{lemma}`
  // undefined (witness 2608.16854; KNOWN_PERL_ERRORS #1061). Guard
  // `perfect_kernel_batch78k::thmtools_declaretheorem_declares_each_listed_name`.
  DefMacro!("\\declaretheorem[]{}",
    "\\@ifnextchar[{\\lx@thmt@declaretheorem@i{#1}{#2}}{\\lx@thmt@declaretheorem@i{#1}{#2}[]}");
  DefMacro!("\\lx@thmt@declaretheorem@i{}{}[]", sub[(first, names, last)] {
    let mut options = first.unwrap_or_default().unlist();
    let last = last.unwrap_or_default().unlist();
    if !options.is_empty() && !last.is_empty() {
      options.push(T_OTHER!(","));
    }
    options.extend(last);
    let comma = T_OTHER!(",");
    let mut out = Vec::new();
    for name in names.unlist().split(|t| *t == comma) {
      let name: Vec<Token> = name.iter().skip_while(|t| t.get_catcode() == Catcode::SPACE).cloned().collect();
      let end = name.iter().rposition(|t| t.get_catcode() != Catcode::SPACE).map_or(0, |i| i + 1);
      if end == 0 {
        continue;
      }
      out.push(T_CS!("\\lx@thmt@declaretheorem"));
      out.push(T_OTHER!("["));
      out.extend(options.iter().cloned());
      out.push(T_OTHER!("]"));
      out.push(T_BEGIN!());
      out.extend(name[..end].iter().cloned());
      out.push(T_END!());
    }
    Ok(Tokens::new(out))
  });
  // Perl: DefPrimitive('\declaretheorem OptionalKeyVals {}', sub { ... }), one name.
  DefPrimitive!("\\lx@thmt@declaretheorem OptionalKeyValsWhole {}", sub[(kv, thmset)] {
    let thmset = defined_name(thmset)?;
    let name = thmset.to_string();

    // Activate any requested style (thm-kv.sty:317-319); without the key the style in force stays, where Perl takes
    // `plain`.
    let style = kv.as_ref().and_then(|k| k.get_value("style")).map(|v| v.revert().unwrap_or_default());
    let outer_style = lookup_register_quiet("\\thm@style");
    if let Some(style) = style.filter(|style| !style.is_empty()) {
      digest(Invocation!(T_CS!("\\thmt@setstyle"), vec![style]))?;
    }

    // Read title/name/heading for theorem type; without one the name is the environment's, case-modified
    // (thm-kv.sty:359 `\thmt@setthmname{\thmt@modifycase #1}`; Perl thmtools.sty.ltxml:80-82 `\MakeUppercase`
    // alone). Witness 1505.04294 (`\declaretheorem[style=mystyle,…]{definition}`: 90 theorems headed "1.1", "1.2"
    // where the PDF prints "Definition 1.1"). Guard `perfect_kernel_batch78k::thmtools_unnamed_theorem_*`.
    let type_tokens: Option<Tokens> = kv.as_ref()
      .and_then(|k| {
        k.get_value("title")
          .or_else(|| k.get_value("name"))
          .or_else(|| k.get_value("heading"))
      })
      .map(|v| v.revert().unwrap_or_default())
      .or_else(|| {
        let mut name = vec![T_CS!("\\thmt@modifycase")];
        name.extend(thmset.clone().unlist());
        Some(Tokens::new(name))
      });

    // Read the numbered keys in their order, the last one deciding: `numbered=no` and the value-less `unnumbered` and
    // `starred` (thm-kv.sty:241-242, `\thmt@isnumberedfalse`) declare an unnumbered theorem, `numbered=yes` a numbered
    // one (:248-262). Perl reads `numbered=no` alone (thmtools.sty.ltxml:84-85), so `[style=myproof, unnumbered]{proof}`
    // was headed "Proof 1" … "Proof 161" where pdflatex prints "Proof" (witnesses 2311.15711, 1706.08429;
    // KNOWN_PERL_ERRORS #1061).
    // Guard `perfect_kernel_batch78k::thmtools_unnumbered_and_starred_declare_unnumbered_theorems`.
    let mut unnumbered = false;
    if let Some(k) = kv.as_ref() {
      for (key, value) in k.get_pairs() {
        match key.as_str() {
          "unnumbered" | "starred" => unnumbered = true,
          "numbered" => {
            let value = value.to_string();
            unnumbered = value.trim() == "no";
          },
          _ => {},
        }
      }
    }
    let flag = if unnumbered { Some(Tokens!()) } else { None };

    // Read sibling/numberlike/sharenumber and parent/numberwithin/within: an unnumbered theorem takes neither
    // (thm-kv.sty:394-404 `\declaretheorem@iii` declares it `*{name}{heading}`), so `[numbered=no,sibling=theorem]`
    // shares no counter. Guard `perfect_kernel_batchcounterchain::thmtools_unnumbered_theorem_takes_no_sibling`.
    // Each is expanded first, by :395 `\protected@edef\thmt@tmp` (AVT.sty:583's `numberwithin=\ifAVT@notes…\relax…`,
    // 2208.14960). Guard `perfect_kernel_batchregtaild::amsthm_relax_counter_argument_names_no_counter`.
    // The last such key decides: a `parent` clears the sibling and a `sibling` the parent (:210-228), where Perl keeps
    // both (thmtools.sty.ltxml:86-89) and 2602.03725's unknown sibling, dropped by its `numberwithin=`, loops.
    let (mut sibling, mut parent) = (None, None);
    if let Some(k) = kv.as_ref().filter(|_| !unnumbered) {
      for (key, value) in k.get_pairs() {
        match key.as_str() {
          "sibling" | "numberlike" | "sharenumber" => (sibling, parent) = (Some(value), None),
          "parent" | "numberwithin" | "within" => (sibling, parent) = (None, Some(value)),
          _ => {},
        }
      }
    }
    let counter_name = |value: Option<&ArgWrap>| -> Result<Option<Tokens>> {
      let name = value.map(|v| do_expand(v.revert().unwrap_or_default())).transpose()?.map(spaces_as_read);
      Ok(name.filter(|name| !name.is_empty()))
    };
    let other = counter_name(sibling)?;
    let within = counter_name(parent)?;

    thmt_newtheorem_predefinition(unnumbered, &thmset, other.as_ref(), type_tokens.as_ref(), within.as_ref())?;
    // (Perl thmtools.sty.ltxml:51-68: a style's keys given to `\declaretheorem` count for this theorem)
    let parameters = style_parameters(&name, kv.as_ref())?;
    in_theorem_style(|| {
      for (register, tokens) in parameters {
        amsthm_sty::raw_theorem::set_tokens(register, tokens)?;
      }
      define_new_theorem(flag, thmset, other, type_tokens, within, None)
    })?;
    if let Some(outer) = outer_style {
      assign_register("\\thm@style", outer, None, vec![])?;
    }
    thmt_newtheorem_postdefinition()?;
    // Handle refname / Refname: after the theorem is declared, as thm-kv.sty:386-391 reads these keys again then
    // (`\thmt@trytwice`'s second branch), over the `\<name>autorefname` thm-autoref's setup gave it (its heading).
    if let Some(refname) = kv.as_ref().and_then(|k| k.get_value("refname")) {
      let refname_str = refname.to_string();
      let parts: Vec<&str> = refname_str.splitn(2, ',').collect();
      let singular = parts.first().map(|s| s.trim()).unwrap_or("");
      let plural = parts.get(1).map(|s| s.trim()).unwrap_or(singular);
      def_macro(T_CS!(s!("\\{name}autorefname")), None,
        Tokens::new(ExplodeText!(singular)), None)?;
      def_macro(T_CS!(s!("\\cref@{name}@name")), None,
        Tokens::new(ExplodeText!(singular)), None)?;
      def_macro(T_CS!(s!("\\cref@{name}@name@plural")), None,
        Tokens::new(ExplodeText!(plural)), None)?;
    }
    if let Some(refname) = kv.as_ref().and_then(|k| k.get_value("Refname")) {
      let refname_str = refname.to_string();
      let parts: Vec<&str> = refname_str.splitn(2, ',').collect();
      let singular = parts.first().map(|s| s.trim()).unwrap_or("");
      let plural = parts.get(1).map(|s| s.trim()).unwrap_or(singular);
      // (thm-autoref.sty:47-58: `Refname=` names the theorem for `\Autoref`, as `refname=` does for `\autoref`)
      def_macro(T_CS!(s!("\\{name}Autorefname")), None,
        Tokens::new(ExplodeText!(singular)), None)?;
      def_macro(T_CS!(s!("\\Cref@{name}@name")), None,
        Tokens::new(ExplodeText!(singular)), None)?;
      def_macro(T_CS!(s!("\\Cref@{name}@name@plural")), None,
        Tokens::new(ExplodeText!(plural)), None)?;
    }
  });

  // \declaretheoremstyle [keyvals] {name}
  // Perl: DefPrimitive('\declaretheoremstyle OptionalKeyVals {}', sub { ... })
  DefPrimitive!("\\declaretheoremstyle OptionalKeyValsWhole {}", sub[(kv, name)] {
    let name_str = name.to_string();
    let given = style_parameters(&name_str, kv.as_ref())?;
    // What the keys leave out is thm-amsthm.sty:97-110's, never the style's before it.
    let mut parameters = vec![
      ("\\thm@headfont", Tokens!(T_CS!("\\bfseries"))),
      ("\\thm@bodyfont", Tokens!(T_CS!("\\normalfont"))),
      ("\\thm@headpunct", Tokens!(T_OTHER!("."))),
      ("\\thm@notefont", default_notefont()),
      ("\\thm@headstyling", Tokens!(T_CS!("\\lx@makerunin"))),
      ("\\thm@headformatter", amsthm_sty::theorem_head_format(&name_str, Tokens!())?),
    ];
    parameters.extend(given);
    // (`\theoremstyle` takes it as any other, `\newtheoremstyle` having defined `\th@<style>`: 2501.19226)
    amsthm_sty::define_style_command(&name_str, parameters)?;
  });

  // NOTE: `restatable`/`restatable*` are intentionally NOT defined here.
  // Perl's thmtools.sty.ltxml does not define them either — the env comes
  // solely from thm-restate.sty (`\newenvironment{restatable}[3][]{...
  // \label{restatable:#3}\expandafter\gdef\csname #3\endcsname{...}}`),
  // which we RequirePackage above. A previous native DefEnvironment here
  // both diverged from Perl AND blocked thm-restate's definition: LaTeX's
  // `\newenvironment{restatable}` refuses to redefine an already-defined
  // env, so when a document loaded thmtools then thm-restate the buggy
  // native version stayed active. That version digested the store-name
  // argument (3rd arg) in text mode, so a name containing `_` (e.g.
  // `two_var_indp`) raised `Error:unexpected:_ Script _ can only appear
  // in math mode` once per use. Witness 2007.12335 (thmtools+thm-restate,
  // `\begin{restatable}{theorem}{two_var_indp}`: Rust-only errors → clean,
  // Perl is clean). The clean thm-restate `\newenvironment` builds
  // `\csname #3\endcsname` (catcode-agnostic) and never typesets `#3`.

  // thm-listof.sty, which this binding stands in for: what `\listoftheorems` lists. Each theorem declared after thmtools
  // is recorded and listed (:123-156, from thm-patch's `\thmt@newtheorem@predefinition`, which `define_new_theorem`
  // runs); the filters (:165-184), the list's keys (:78-100) and its group (:45-49) are the package's. The entry layout
  // (`\ll@<env>`, `numwidth`, `swapnumber`) is the TOC's. Perl reads only `ignoreall` and `show` (thmtools.sty.ltxml),
  // the commands undefined (KNOWN_PERL_ERRORS #1339; 2408.09583; 1811.07060 ships thm-listof.sty).
  RawTeX!(r"\providecommand\listtheoremname{List of Theorems}
\def\thmt@allenvs{\@gobble}
\newcommand\thmt@recordenvname{\edef\thmt@allenvs{\thmt@allenvs,\thmt@envname}}
\newcommand\thmt@mklistcmd{\expandafter\gdef\csname thmt@contentsline@\thmt@envname\endcsname{\thmt@contentslineShow}}
\def\thmt@newtheorem@predefinition{\thmt@mklistcmd\thmt@recordenvname\thmt@autorefsetup\lx@thmt@keep@original}
\newcommand\listoftheorems[1][]{\begingroup\setlisttheoremstyle{#1}\lx@thmt@listoftheorems\endgroup}
\newcommand\setlisttheoremstyle[1]{\kvsetkeys{thmt-listof}{#1}}
\define@key{thmt-listof}{numwidth}{\def\thmt@listnumwidth{#1}}
\define@key{thmt-listof}{ignore}[\thmt@allenvs]{\ignoretheorems{#1}}
\define@key{thmt-listof}{onlynamed}[\thmt@allenvs]{\onlynamedtheorems{#1}}
\define@key{thmt-listof}{show}[\thmt@allenvs]{\showtheorems{#1}}
\define@key{thmt-listof}{ignoreall}[true]{\ignoretheorems{\thmt@allenvs}}
\define@key{thmt-listof}{showall}[true]{\showtheorems{\thmt@allenvs}}
\define@key{thmt-listof}{title}{\def\listtheoremname{#1}}
\newif\ifthmt@listswap
\def\thmt@TRUE{true}
\def\thmt@FALSE{false}
\define@key{thmt-listof}{swapnumber}[true]{\def\thmt@tmp{#1}%
  \ifx\thmt@tmp\thmt@TRUE\thmt@listswaptrue\else\ifx\thmt@tmp\thmt@FALSE\thmt@listswapfalse
  \else\PackageError{thmtools}{Unknown value `#1' to key swapnumber}{}\fi\fi}
\providecommand*\thmt@listnumwidth{2.3em}
\providecommand\thmtformatoptarg[1]{ (#1)}
\newcommand\showtheorems[1]{\@for\thmt@thm:=#1\do{\typeout{showing \thmt@thm}%
  \expandafter\let\csname thmt@contentsline@\thmt@thm\endcsname=\thmt@contentslineShow}}
\newcommand\ignoretheorems[1]{\@for\thmt@thm:=#1\do{%
  \expandafter\let\csname thmt@contentsline@\thmt@thm\endcsname=\thmt@contentslineIgnore}}
\newcommand\onlynamedtheorems[1]{\@for\thmt@thm:=#1\do{%
  \global\expandafter\let\csname thmt@contentsline@\thmt@thm\endcsname=\thmt@contentslineIfNamed}}
\let\thmt@hygobble\@empty
\def\thmt@contentslineIgnore#1#2#3{\thmt@hygobble}
\def\thmt@contentslineShow{\thmt@contentsline}
\def\thmt@contentslineIfNamed#1#2#3{\thmt@ifhasoptname #2\thmtformatoptarg\@nil{\thmt@contentslineShow{#1}{#2}{#3}}%
  {\thmt@contentslineIgnore{#1}{#2}{#3}}}
\def\thmt@ifhasoptname #1\thmtformatoptarg#2\@nil{\ifx\@nil#2\@nil\expandafter\@secondoftwo\else
  \expandafter\@firstoftwo\fi}");

  // thm-patch.sty:127-134 keeps each theorem it wraps as `\thmt@original@<env>`: amsthm's meaning (amsthm.sty:84-87,
  // :104-108, :122-127), whose last argument papers read for the name (1803.06011, 2003.06820, 1503.09097, 1410.0893), and
  // `\@endtheorem` (1906.09162). Built before the declaration, the theorem's style in force.
  RawTeX!(r"\def\lx@thmt@keep@@original{\@ifundefined{lx@amsthm@begin@style}{}{%
  \protected@edef\thmt@tmp{\thmt@thmname}\toks@\expandafter{\thmt@tmp}%
  \expandafter\edef\csname thmt@original@\thmt@envname\endcsname{\noexpand\@thm
    {\ifthmt@isstarred\else\let\noexpand\thm@swap\if S\thm@swap\noexpand\@firstoftwo\else\noexpand\@gobble\fi\fi
    \expandafter\noexpand\csname th@\the\thm@style\endcsname}%
    {\ifthmt@isstarred\else\thmt@envname\fi}{\the\toks@}}%
  \expandafter\let\csname thmt@original@end\thmt@envname\endcsname\@endtheorem}}
\let\lx@thmt@keep@original\lx@thmt@keep@@original");

  // Perl: DefConstructor('\listoftheorems OptionalKeyVals', ...), after the keys ran in the list's group: every theorem
  // ("thm") while none is filtered out, else the listed environments' lists.
  DefConstructor!("\\lx@thmt@listoftheorems",
    "<ltx:TOC lists='#lists' scope='global'><ltx:title>#name</ltx:title></ltx:TOC>",
    properties => sub[_args] {
      let title = Stored::from(digest_in_group(T_CS!("\\listtheoremname"))?);
      Ok(stored_map!("name" => title, "lists" => listed_theorems()?))
    });
});

/// thm-amsthm.sty:107, amsthm.sty:174
fn default_notefont() -> Tokens { mouth::tokenize_internal("\\fontseries\\mddefault\\upshape") }

/// The theorem parameters the keys of a style set (Perl thmtools.sty.ltxml:51-68 `thmtools_style`). `headformat=` and
/// `headstyle=` are the head itself, written with `\NAME`, `\NUMBER` and `\NOTE` or named (thm-amsthm.sty:60-94;
/// 1804.06840, 2501.19226, 2503.17572, 2511.06582); Perl reads `swapnumber` alone and drops it.
fn style_parameters(style: &str, kv: Option<&KeyVals>) -> Result<Vec<(&'static str, Tokens)>> {
  let value = |key: &str| {
    kv.and_then(|k| k.get_value(key))
      .map(|v| v.revert().unwrap_or_default())
  };
  // (:47, :95: the font's last command takes the note's `(…)` and sets it between the two groups given; 2405.20211)
  let notefont = match value("notebraces") {
    Some(braces) if !braces.is_empty() => {
      let mut font = value("notefont").unwrap_or_else(default_notefont).unlist();
      font.push(T_CS!("\\thmt@embrace"));
      font.extend(braces.unlist());
      Some(Tokens::new(font))
    },
    _ => value("notefont"),
  };
  let mut saved: Vec<(&'static str, Tokens)> = Vec::new();
  for (key, register) in [
    ("headfont", "\\thm@headfont"),
    ("headpunct", "\\thm@headpunct"),
    ("bodyfont", "\\thm@bodyfont"),
  ] {
    if let Some(mut tokens) = value(key) {
      if key == "headfont" {
        tokens = amsthm_sty::head_font_with_indent(tokens);
      }
      saved.push((register, tokens));
    }
  }
  if let Some(font) = notefont {
    saved.push(("\\thm@notefont", font));
  }
  // (:49-54: a line break after the head, as argument 8 of `\newtheoremstyle`)
  let breaks = value("postheadspace").is_some_and(|space| space.to_string().trim() == "\\newline");
  if breaks || kv.is_some_and(|k| k.has_key("break")) {
    saved.push(("\\thm@headstyling", Tokens!()));
  }
  if let Some(format) = value("headformat").or_else(|| value("headstyle"))
    && !format.is_empty()
  {
    let named = T_CS!(s!("\\thmt@headstyle@{format}"));
    let format = if has_meaning(&named) {
      Tokens!(named)
    } else {
      format
    };
    let mut head = mouth::tokenize_internal(
      "\\def\\NAME{\\the\\thm@headfont #1}\\def\\NUMBER{{\\@upn{#2}}}\
       \\def\\NOTE{\\if=#3=\\else{ \\the\\thm@notefont(#3)}\\fi}",
    )
    .unlist();
    head.extend(format.unlist());
    let head = amsthm_sty::theorem_head_format(style, Tokens::new(head))?;
    saved.push(("\\thm@headformatter", head));
  }
  Ok(saved)
}

/// The `lists` of `\listoftheorems`: the recorded environments (`\thmt@allenvs`) whose `\thmt@contentsline@<env>` is
/// not thm-listof's `\thmt@contentslineIgnore`, or `thm` when that is all of them. One under `\onlynamedtheorems`
/// (`\thmt@contentslineIfNamed`) is listed whole, with a Warning: a theorem's `inlist` does not record its name.
fn listed_theorems() -> Result<String> {
  let envs = match lookup_definition(&T_CS!("\\thmt@allenvs"))? {
    Some(defn) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.to_string(),
      _ => String::new(),
    },
    None => String::new(),
  };
  let (ignore, if_named) = (
    T_CS!("\\thmt@contentslineIgnore"),
    T_CS!("\\thmt@contentslineIfNamed"),
  );
  let mut listed = Vec::new();
  let mut filtered = false;
  for env in envs
    .split(',')
    .filter(|env| !env.is_empty() && *env != "\\@gobble")
  {
    let filter = T_CS!(s!("\\thmt@contentsline@{env}"));
    if x_equals(&filter, &ignore) {
      filtered = true;
      continue;
    }
    if x_equals(&filter, &if_named) {
      Warn!(
        "unsupported",
        "\\onlynamedtheorems",
        s!(
          "The list of theorems lists every {env}, named or not: a theorem's name is not recorded for its list"
        )
      );
    }
    listed.push(theorem_list_name(env));
  }
  // (none listed: a list name no theorem carries, as an empty one would read as the table of contents)
  Ok(if !filtered {
    String::from("thm")
  } else if listed.is_empty() {
    String::from("theorem:")
  } else {
    listed.join(" ")
  })
}
