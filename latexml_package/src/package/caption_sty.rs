use latexml_core::{definition::ExpansionBody, mouth::tokenize};

use crate::prelude::*;

/// The label separator `labelsep=default` (or none set) names: caption's default for the document class
/// (`default` under an AMS class, else `colon`), set as caption loads.
const CAPTION_DEFAULT_LABELSEP: &str = "lx@caption@default@labelsep";

/// The class caption fonts knob (user ruling 2026-10-22), off by default: a class binding ports its caption format as
/// names and separators ("Fig. 1. text", "TABLE I" over the text), and the fonts the class sets its caption labels and
/// text in (acmart's bold or small sans serif, IEEEtran's small caps and compsoc sans serif, jfm's small caps, webofc's
/// and jinstpub's bold label) only with this set, so an HTML theme styles every caption alike. Set by latexml.sty's
/// `classcaptionfonts` option ahead of the class, which ar5iv.sty takes too and passes on with its own options
/// (ar5iv_sty.rs): `--preload=[classcaptionfonts]ar5iv.sty`, or `--preload=[classcaptionfonts]latexml.sty` without
/// ar5iv. Not a second preload of latexml.sty beside ar5iv.sty's: a preload's options go to `opt@<name>.<ext>` only
/// (core_interface.rs), so after ar5iv.sty a repeat load has no new options to apply (content.rs
/// `apply_repeat_options`), and before it latexml.sty takes its options alone and ar5iv's are lost (docs/SYNC_STATUS.md);
/// `noclasscaptionfonts` clears it. Readers: [`class_caption_fonts`]. Not the class's, so not behind it: a package's own caption fonts (algorithm2e's
/// `\fnum@font@algorithm`) and the document's `\captionsetup` keys. OXIDIZED_DESIGN_DIVERGENCES #884. Guards
/// `perfect_kernel_batch78y::*_with_class_caption_fonts`.
pub const CLASS_CAPTION_FONTS: &str = "CLASS_CAPTION_FONTS";

/// Whether a class binding sets its caption fonts ([`CLASS_CAPTION_FONTS`]), read as the class loads.
pub fn class_caption_fonts() -> bool { lookup_bool(CLASS_CAPTION_FONTS) }

/// caption.sty:314 `\@nameuse{caption@#1typehook}` in `\caption@@settype{sub}`: entering a sub-type (a sub-float, a
/// `{subcaptiongroup}`, a `\subcaption`, a `\phantomsubcaption`) runs what packages added to `\caption@subtypehook`, in
/// the sub-type's group; what it typesets is returned to stand where it ran. Not inside a sub-type already (caption.sty:327
/// `\caption@ifsubtype`): callers run it only when `\@captype` was not `sub…`.
pub fn run_caption_subtype_hook() -> Result<Vec<Digested>> {
  let ink = digest(caption_subtype_hook())?;
  Ok(if ink.is_empty()? {
    Vec::new()
  } else {
    vec![ink]
  })
}

/// `\@nameuse{caption@subtypehook}`, for a macro entering the sub-type.
fn caption_subtype_hook() -> Tokens {
  // caption.sty:657 `\let\caption\caption@subcaption`: a sub-float's caption is caption's own, whatever the figure made
  // of `\caption` (a figure that stores its caption: `\renewcommand{\caption}[2][]{\global\def\mdccap{#2}}`, 2008.07073).
  Tokens!(
    T_CS!("\\let"),
    T_CS!("\\caption"),
    T_CS!("\\caption@subcaption"),
    T_CS!("\\@nameuse"),
    T_BEGIN!(),
    Explode!("caption@subtypehook"),
    T_END!()
  )
}

/// Environments whose body is read VERBATIM from the raw input, so `\captionof`
/// must not open one to host its caption — the terminator it would need is in
/// the token stream, where such an environment never looks. See
/// `\@captionof@` below.
const VERBATIM_BODY_ENVS: &[&str] = &[
  "lstlisting",
  "lstlisting*",
  "verbatim",
  "verbatim*",
  "Verbatim",
  "Verbatim*",
  "BVerbatim",
  "LVerbatim",
  "SaveVerbatim",
  "minted",
  "alltt",
];

/// `\newfloatsetup{<key>=<value>}`, newfloat loaded (caption3.sty:1351-1360 `\caption@newfloat`).
fn newfloat_setting(key: &str, value: &Tokens) -> Tokens {
  let mut call = vec![T_CS!("\\lx@caption@newfloat"), T_BEGIN!()];
  call.extend(ExplodeText!(key));
  if !key.ends_with("without") {
    call.push(T_OTHER!("="));
    call.extend(value.unlist_ref().iter().copied());
  }
  call.push(T_END!());
  Tokens::new(call)
}

#[rustfmt::skip]
LoadDefinitions!({
  // caption3.sty:209: `\DeclareCaptionOption` defines its keys with keyval's `\define@key`.
  RequirePackage!("keyval");
  // Loaded as caption3's stand-in (floatrow.sty:39 `\RequirePackage{caption3}`; caption3 has no binding and falls back
  // to this one, content.rs `find_file_fallback`): TeX loads caption's kernel alone, which leaves the class's
  // `\@makecaption` in place, so a class binding that models its own caption format keeps it (jfm_cls.rs; 2312.13002,
  // 2111.12004). Guard `perfect_kernel_batch78a::jfm_copy_caption_kept_with_floatrow`.
  if lookup_string("fallback_request") == "caption3" {
    RawTeX!(r"\gdef\lx@caption@kernel@only{}");
  }
  // caption.sty:170 `\let\AtCaptionPackage\@firstofone`: code a class hands it runs
  // at once, caption being loaded (langscibook.cls; class census 2026-09-24).
  Let!("\\AtCaptionPackage", "\\@firstofone");
  // Perl: caption.sty.ltxml
  // Basically all of this is ignorable (other than needing the macros defined).
  // In principle, we could make use of some of the fonts...

  // Perl L24-59: DefKeyVal declarations for caption package. A key caption3.sty's
  // `\DeclareCaptionOption` gives no default has none here, where Perl gives it an empty one (`\captionsetup{font}`).
  DefKeyVal!("caption", "format", "");
  DefKeyVal!("caption", "indentation", "Dimension", "0pt");
  DefKeyVal!("caption", "labelformat", "");
  DefKeyVal!("caption", "labelsep", "");
  DefKeyVal!("caption", "textformat", "");
  DefKeyVal!("caption", "justification", "");
  DefKeyVal!("caption", "singlelinecheck", "", "");
  DefKeyVal!("caption", "font", "");
  DefKeyVal!("caption", "labelfont", "");
  DefKeyVal!("caption", "textfont", "");
  DefKeyVal!("caption", "font+", "");
  DefKeyVal!("caption", "labelfont+", "");
  DefKeyVal!("caption", "textfont+", "");
  DefKeyVal!("caption", "margin", "Dimension");
  DefKeyVal!("caption", "margin*", "Dimension");
  DefKeyVal!("caption", "minmargin", "Dimension");
  DefKeyVal!("caption", "maxmargin", "Dimension");
  DefKeyVal!("caption", "parskip", "Dimension");
  DefKeyVal!("caption", "width", "Dimension");
  DefKeyVal!("caption", "oneside", "", "");
  DefKeyVal!("caption", "twoside", "", "");
  DefKeyVal!("caption", "hangindent", "Dimension");
  DefKeyVal!("caption", "style", "");
  DefKeyVal!("caption", "skip", "Dimension");
  DefKeyVal!("caption", "position", "");
  DefKeyVal!("caption", "figureposition", "");
  DefKeyVal!("caption", "tableposition", "");
  DefKeyVal!("caption", "list", "", "");
  DefKeyVal!("caption", "listformat", "");
  DefKeyVal!("caption", "name", "");
  DefKeyVal!("caption", "type", "");
  // caption.sty:284: `type*` sets the type as `type` does, without the anchor.
  DefKeyVal!("caption", "type*", "");
  // caption.sty:285-286 `\DeclareCaptionOptionNoValue`: they enter the sub-type where `\captionsetup` runs.
  DefKeyVal!("caption", "subtype", "", "");
  DefKeyVal!("caption", "subtype*", "", "");
  // Additional caption.sty options not in Perl's pre-registration list.
  // Rust-only divergence paired with `21e730e71e` Info→Warn promotion.
  // The first list's keys have a default in caption3.sty and caption.sty (TL 2025), or are none of theirs; the second
  // list's have none. `hypcap` warned in 3 papers of arXiv 2605 (2605.14865, the NeurIPS and ACL templates'
  // `\usepackage[hypcap=true]{caption}`).
  for key in [
    "compatibility", "ignoreLTcapwidth", "captionlinewidth", "subskip",
    "rule", "ruled", "boxed", "above", "below", "outside", "inside",
    "centerlast", "centering", "raggedright", "raggedleft",
    "config", "debug", "FPlist", "FPref", "hypcap", "indent",
    "indention", "listof", "lofdepth", "lotdepth", "slc", "strut",
    "figurewithout", "tablewithout", "without",
  ] {
    DefKeyVal!("caption", key, "", "");
  }
  for key in [
    "calcmargin", "subrefformat", "belowskip", "aboveskip", "labelseparator", "options",
    "box", "boxcolor", "boxsep", "calcwidth", "figurename", "figurewithin", "hypcapspace",
    "list-entry", "listfigurename", "listtablename", "listtype", "listtype+", "parbox",
    "parindent", "size", "tablename", "tablewithin", "within",
  ] {
    DefKeyVal!("caption", key, "");
  }

  // A key `\DeclareCaptionOption` declared (see below), which `\captionsetup` runs.
  DefPrimitive!("\\lx@caption@declared{}", sub[(key)] {
    assign_value(&s!("CAPTION_DECLARED_{}", key.to_string()), Stored::Bool(true), Some(Scope::Global));
  });

  // Perl L62-68: \captionsetup stores key-value pairs as CAPTION_{key}
  // in state. Perl uses `RequiredKeyVals:caption` so brace-nested and
  // quoted values parse correctly; the prior Rust version accepted
  // `{}` and manually split on `,`, which mis-parsed values containing
  // commas inside braces (e.g. `font={normal,bold}`).
  // Perl L62-68: \captionsetup stores key-value pairs as CAPTION_{key}
  // in state. Supports optional * and single or double optional argument:
  // \captionsetup*[<type>][<subtype>]{<keyvals>}
  // Used by bicaption, subcaption, etc. (e.g. \captionsetup[figure][bi-second]{name=Figure})
  DefPrimitive!(
    "\\captionsetup OptionalMatch:* [] [] RequiredKeyVals:caption",
    sub[(_star, type_opt, subtype_opt, kv)] {
      let type_prefix = type_opt
        .as_ref()
        .map(|t| t.to_string())
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s}_"))
        .unwrap_or_default();
      let sub_prefix = subtype_opt
        .as_ref()
        .map(|st| st.to_string())
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s}_"))
        .unwrap_or_default();
      // A typed `\captionsetup[type]`/`[type][sub]` stores its keys for that type only (`\caption@setup@options`,
      // caption3.sty:252-262): subfig's `\captionsetup[subfloat]{labelformat=empty}` must not empty every
      // figure's label, now that the main captions read these settings (`caption_format_tokens`).
      let typed = !type_prefix.is_empty() || !sub_prefix.is_empty();
      // An untyped `\captionsetup` inside a float comes after the float type's options, which caption applied when
      // the float began (`\caption@xfloat` → `\caption@settype`, caption.sty:271-274, :315), so it overrides them for
      // the rest of the float: its keys are also that type's here, locally (a `\captionof{table}` in a figure under
      // `\captionsetup[figure]{labelsep=period}` + `\captionsetup{labelsep=space}` is "Table 1 …", rev77s3 probe p1).
      let mut current_type = if typed { None } else { caption_current_type()? };
      for (key, value) in kv.get_pairs() {
        if kv.lacks_a_value(key) {
          Digest!(keyvals::no_value_report(key))?;
          continue;
        }
        // The value's tokens, and its text for the keyword values (`labelsep=period`, `font={small,it}`), read back
        // without welding (`untex`).
        let value_tokens = value.clone().owned_tokens().unwrap_or_default();
        let text_value = match value {
          // A `Dimension` key's value (`skip=20pt`) is read already: its length (issue #787).
          ArgWrap::Dimension(length) => length.to_attribute(),
          _ => caption_value(value_tokens.clone().untex_string().as_str()),
        };
        let prefix = s!("CAPTION_{type_prefix}{sub_prefix}");
        // caption3.sty:842-848: `font+=`/`labelfont+=`/`textfont+=` add to the font a `font=` sets anew.
        if let Some(base) = key.strip_suffix('+') {
          let previous = [s!("{prefix}{base}"), s!("CAPTION_{base}")]
            .iter()
            .map(|k| lookup_string(k))
            .find(|v| !v.is_empty())
            .unwrap_or_default();
          let joined = if previous.is_empty() { text_value.clone() } else { s!("{previous},{text_value}") };
          if let Some(captype) = &current_type {
            assign_value(&s!("CAPTION_{captype}_{base}"), Stored::String(pin(joined.clone())), None);
          }
          assign_value(&s!("{prefix}{base}"), Stored::String(pin(joined)), None);
          continue;
        }
        let key = match key.as_str() {
          "type*" if !typed => "type",
          // caption3.sty:774-775: `labelseparator` is `labelsep`.
          "labelseparator" => "labelsep",
          // caption3.sty:674: `slc` is `singlelinecheck`.
          "slc" => "singlelinecheck",
          other => other,
        };
        assign_value(&s!("{prefix}{key}"), Stored::String(pin(text_value.clone())), None);
        if let Some(captype) = &current_type {
          assign_value(&s!("CAPTION_{captype}_{key}"), Stored::String(pin(text_value.clone())), None);
        }
        if key == "name" {
          assign_value(&s!("{prefix}name@tokens"), Stored::Tokens(value_tokens.clone()), None);
        }
        if !typed {
          match key {
            // caption3.sty:1347-1350: `name=` names the current float type (`\@namedef{\@captype name}`); outside a
            // float there is no type to name.
            "name" if has_meaning(&T_CS!("\\@captype")) => {
              let captype = do_expand(T_CS!("\\@captype"))?.to_string();
              let mut call = vec![T_CS!("\\lx@caption@setname"), T_BEGIN!()];
              call.extend(ExplodeText!(captype.trim()));
              call.push(T_END!());
              call.push(T_BEGIN!());
              call.extend(value_tokens.clone().unlist());
              call.push(T_END!());
              Digest!(Tokens::new(call))?;
            },
            // caption3.sty:1336-1345: `figurename=`/`tablename=`/`listfigurename=`/`listtablename=` set the names
            // as newfloat's `\newfloat@setname` does (`\caption@SetName`), so babel's `\captions<language>` at
            // `\begin{document}` keeps them.
            "figurename" | "tablename" | "listfigurename" | "listtablename" => {
              let name = key.strip_suffix("name").unwrap_or(key);
              let mut call = vec![T_CS!("\\lx@caption@SetName"), T_BEGIN!()];
              call.extend(ExplodeText!(name));
              call.push(T_END!());
              call.push(T_BEGIN!());
              call.extend(value_tokens.clone().unlist());
              call.push(T_END!());
              Digest!(Tokens::new(call))?;
            },
            // caption3.sty:1351-1360: numbers, by newfloat's own settings
            "figurewithin" | "figurewithout" | "tablewithin" | "tablewithout" | "within" | "without" => {
              Digest!(newfloat_setting(key, &value_tokens))?;
            },
            _ => {},
          }
        } else if matches!(key, "within" | "without") && let Some(captype) = &type_opt {
          // A typed one is set as each float of the type begins, and for every type (`\caption@settype`,
          // caption3.sty:1357-1360): figures too are numbered on from the first `prog`.
          let mut call = vec![T_CS!("\\lx@caption@type@setting"), T_BEGIN!()];
          call.extend(captype.unlist_ref().iter().copied());
          call.extend([T_END!(), T_BEGIN!()]);
          call.extend(newfloat_setting(key, &value_tokens).unlist());
          call.push(T_END!());
          Digest!(Tokens::new(call))?;
        }
        // `type=`/`type*=` are `\setcaptiontype` → `\caption@settype` (caption.sty:283-284,
        // :288-297, :300-303), which a float's begin also runs, so a `\ContinuedFloat` after
        // `\captionsetup{type=figure}` in a minipage continues, and one before it is dropped.
        // It sets `\@captype` (:313), which a `\subcaptionbox` or `\caption` in that minipage
        // reads: unset, they built `\c@\@captype` (2609.06557, 32742; KNOWN_PERL_ERRORS #504).
        if (key == "type" || key == "type*") && !typed {
          let mut call = vec![T_CS!("\\caption@settype"), T_BEGIN!()];
          call.extend(value.clone().owned_tokens().unwrap_or_default().unlist());
          call.push(T_END!());
          Digest!(Tokens::new(call))?;
        }
        // The keys after it are the sub-type's (`\caption@@settype{sub}`, caption.sty:308-322).
        if !typed && matches!(key, "subtype" | "subtype*") {
          Digest!(Tokens!(T_CS!("\\setcaptionsubtype"), T_CS!("\\relax")))?;
          current_type = caption_current_type()?;
        }
      }
      // caption's `\captionsetup` sets its keys (`\caption@setkeys{caption}`, caption3.sty:244-
      // 259): a key a document or package declared with `\DeclareCaptionOption` runs its code. A
      // typed `\captionsetup[type]`/`[type][sub]` only stores them for that type
      // (`\caption@setup@options`, :252-262): bicaption's `\captionsetup[bi-second]{bi-second}`
      // (sjtuthesis.cls:730-735, cquthesis.cls:341-350) must not rename every figure.
      let untyped = type_prefix.is_empty() && sub_prefix.is_empty();
      for (key, value) in kv.get_pairs().filter(|(key, _)| untyped && !kv.lacks_a_value(key)) {
        if lookup_bool(&s!("CAPTION_DECLARED_{key}")) {
          let mut call = vec![T_CS!(s!("\\KV@caption@{key}")), T_BEGIN!()];
          call.extend(value.clone().owned_tokens().unwrap_or_default().unlist());
          call.push(T_END!());
          Digest!(Tokens::new(call))?;
        }
      }
    }
  );
  // (from caption's own options newfloat waits for the end of the package, or the options after this one are lost)
  RawTeX!(r"\def\lx@caption@newfloat#1{\ifdefined\newfloatsetup\newfloatsetup{#1}\else
  \begingroup\def\@tempa{caption}\expandafter\endgroup\ifx\@currname\@tempa
    \AtEndOfPackage{\lx@caption@@newfloat{#1}}\else\lx@caption@@newfloat{#1}\fi\fi}
\def\lx@caption@@newfloat#1{\RequirePackage{newfloat}\newfloatsetup{#1}}
\def\lx@caption@type@setting#1#2{\AtBeginDocument{\ifdefined\newfloatsetup\else\RequirePackage{newfloat}\fi}%
  \ifdefined\AddToHook\AddToHook{env/#1/begin}{#2}\else#2\fi}");
  // caption3.sty:178-191 `\caption@AtBeginDocument[*]{code}`: code for `\begin{document}`, the starred after the rest;
  // inside the document it runs at once. Classes queue their package checks with it (oasics-v2021.cls:725 2608.11802,
  // 2607.26704; no-lipics-v2022.cls:988 2403.18812; tgdk-v2021). Perl's caption.sty.ltxml lacks it (KNOWN_PERL_ERRORS
  // #848).
  RawTeX!(r"\let\caption@begindocumenthook\@empty\let\caption@@begindocumenthook\@empty
  \def\caption@AtBeginDocument{\@ifstar{\g@addto@macro\caption@@begindocumenthook}{\g@addto@macro\caption@begindocumenthook}}
  \AtBeginDocument{\def\caption@AtBeginDocument{\@ifstar{\g@addto@macro\caption@@begindocumenthook}\@firstofone}%
    \caption@begindocumenthook\let\caption@begindocumenthook\relax
    \def\caption@AtBeginDocument{\@ifstar\@firstofone\@firstofone}%
    \caption@@begindocumenthook\let\caption@@begindocumenthook\relax}");
  // caption.sty:258-269: `\caption@redefine` gives `\caption` back its caption.sty meaning at `\begin{document}`, in that
  // hook code, so a preamble redefinition does not last (2305.19664, 2006.04315 call themselves through one); caption3
  // alone has none. The floats and the locked `\@caption` are native: nothing of `\@xfloat` to wrap.
  RawTeX!(r"\def\caption@redefine{\let\caption\caption@caption}
\caption@AtBeginDocument{\@ifundefined{lx@caption@kernel@only}{\caption@redefine}{}\let\caption@redefine\relax}");
  // caption3.sty:1349-1350 `\caption@setname{type}{name}` = `\@namedef{<type>name}{name}`; for a float.sty type
  // (`\fname@<type>` defined) caption.sty:882-884 names it with `\floatname` too, which its own caption prints
  // (`\captionsetup[listing]{name=Snip}` of minted's float.sty `listing`: pdflatex "Snip 1:", review rev78s2 probe m10;
  // algorithm.sty's "Proc 1", m11).
  RawTeX!(r"\def\lx@caption@setname#1#2{\@ifundefined{fname@#1}{}{\ifdefined\floatname\floatname{#1}{#2}\fi}\@namedef{#1name}{#2}}");
  // caption3.sty:1344-1345 `\caption@SetName` is newfloat.sty:179-188 `\newfloat@setname`: the name is set, and added
  // to the current language's `\captions<language>` (babel, polyglossia), which `\begin{document}` runs and which
  // would otherwise reset it ("Figure" again under `[english]{babel}`).
  RawTeX!(r"\def\lx@caption@SetName#1#2{\lx@caption@setname{#1}{#2}\begingroup
  \ifcsname languagename\endcsname\ifcsname captions\languagename\endcsname
  \expandafter\g@addto@macro\csname captions\languagename\endcsname{\lx@caption@setname{#1}{#2}}\fi\fi
  \endgroup}");
  // caption3.sty:629-637 `\DeclareCaptionStyle{<name>}[<single-line options>]{<options>}`: a named set of settings, which
  // a float.sty float takes when its float style has that name (caption.sty:864 `\caption@setstyle*\float@style`;
  // `float_style_setting`): the AAAI templates' `\DeclareCaptionStyle{ruled}{labelfont=normalfont,labelsep=colon,…}`
  // makes their ruled algorithms "Algorithm 1: …" (2512.05464). The single-line options are not read (no line measure).
  // Perl's caption.sty.ltxml:71 makes it a no-op, so a ruled float.sty float keeps the global caption format
  // (KNOWN_PERL_ERRORS #1139; 2106.08363, 2109.00138, 2412.15287).
  DefPrimitive!("\\DeclareCaptionStyle{} [] RequiredKeyVals:caption", sub[(name, _single, kv)] {
    let pairs: Vec<(String, String)> = kv
      .get_pairs()
      .map(|(key, value)| {
        let text = value.clone().owned_tokens().unwrap_or_default().untex_string();
        (key.to_string(), caption_value(text.as_str()))
      })
      .collect();
    declare_caption_style(name.to_string().trim(), &pairs);
  });
  // caption3.sty:1753-1756: the public float-type API lazy-loads newfloat and
  // delegates (`\DeclareCaptionType[opts]{type}[singular][listname]`);
  // pygmentex.sty:23 `\DeclareCaptionType{pygcode}[Listagem][Lista de
  // listagens]` (pygmentex ×2, hvpygmentex). Perl's caption.sty.ltxml omits it.
  // Guard: `perfect_kernel_batch54::declare_caption_type_makes_a_float`.
  RawTeX!(r"\newcommand\DeclareCaptionType{\RequirePackage{newfloat}\DeclareFloatingEnvironment}");
  // caption3.sty:730-739: a label format is a two-argument macro (name, number) the caption label is
  // built with (`labelformat=<name>`); the predefined ones, less `autodot`; `original` (the default)
  // is its fallback, `simple` (:740-745), there being no kernel `\fnum@<type>` of its own to keep.
  // subcaption's sub-captions read theirs (`\fnum@sub<type>`, subcaption_sty.rs).
  RawTeX!(r"\def\DeclareCaptionLabelFormat#1#2{%
\expandafter\long\expandafter\def\csname caption@labelformat@#1\endcsname##1##2{#2}}
\DeclareCaptionLabelFormat{empty}{}
\DeclareCaptionLabelFormat{simple}{\bothIfFirst{#1}{\nobreakspace}#2}
\DeclareCaptionLabelFormat{parens}{\bothIfFirst{#1}{\nobreakspace}(#2)}
\DeclareCaptionLabelFormat{brace}{\bothIfFirst{#1}{\nobreakspace}#2)}
\DeclareCaptionLabelFormat{unnumbered}{#1}
\DeclareCaptionLabelFormat{original}{\bothIfFirst{#1}{\nobreakspace}#2}
\let\caption@labelformat@default\caption@labelformat@original");
  // `\DeclareCaptionLabelSeparator{name}{body}` — caption3.sty L289 stores
  // body in `\caption@lsep@<name>`. floatrow.sty L1185 lets its
  // `\DeclareFloatSeparators` to this, and its option `capbesidesep=<name>`
  // looks up `\caption@lsep@<name>` via `\@ifundefined`. A no-op stub
  // makes every floatrow separator option fire
  // `Error:latex:\GenericError Package floatrow Error: Undefined float
  // separator '<name>'`. Witness 2403.03161 (capbesidesep=quad).
  // The `*` form (caption3 L780 `\DeclareCaptionLabelSeparator*{quad}{\quad}`)
  // sets a "no autobreak" flag; HTML rendering ignores autobreaks so
  // accepting the same body for both forms is fine.
  DefMacro!("\\DeclareCaptionLabelSeparator OptionalMatch:* {}{}",
    "\\expandafter\\def\\csname caption@lsep@#2\\endcsname{#3}");
  // Standard caption3.sty separators (L304-307 + L780). Pre-register
  // so floatrow's `capbesidesep=<std-name>` resolves without needing
  // the raw caption3.sty to load. Witness 2403.03161.
  RawTeX!(
    r"\DeclareCaptionLabelSeparator{none}{}%
\DeclareCaptionLabelSeparator{colon}{: }%
\DeclareCaptionLabelSeparator{period}{. }%
\DeclareCaptionLabelSeparator{space}{ }%
\DeclareCaptionLabelSeparator{quad}{\quad}%
\DeclareCaptionLabelSeparator{newline}{\captionnewline}%
\DeclareCaptionLabelSeparator{endash}{\space\textendash\space}%
\DeclareCaptionLabelSeparator{gobble}{ }%
\DeclareCaptionLabelSeparator{gobbletwo}{}%
\providecommand*\captionnewline{\\\relax}%
\def\caption@labelsep@crlist{newline}%
\newcommand*\caption@LabelSeparatorWithNewline[1]{\edef\caption@labelsep@crlist{\caption@labelsep@crlist,#1}}");
  // caption3.sty (2023, v2.4d) :767 also defines `\caption@lsep@default`; a
  // loaded caption3 is detected by babel-hungarian through it —
  // magyar.ldf:1882-1898 `\ifx\caption@lsep\caption@lsep@default
  // \caption@setdefaultlabelsep{period}\fi` calls a caption3 internal REMOVED
  // in 2023 only when both are undefined (two undefined cs `\ifx` true), so
  // without this definition the seeding above sent elteikthesis/elteiktdk into
  // the deprecated call (RUST-ONLY: Perl seeds no separators). Guard:
  // `perfect_kernel_batch56::caption_lsep_default_keeps_magyar_off_the_removed_internal`.
  RawTeX!(r"\newcommand*\caption@lsep@default{\caption@labelseparator@default\caption@labelsep}");
  // caption3.sty:1125-1171 reads the document class for its defaults: an AMS or SMF class (`\@captionheadfont`
  // defined: amsart, amsbook, amsproc and the classes built on them, acmart; ams_support_sty.rs) loads
  // caption-ams-smf.sto, whose `\DeclareCaptionLabelSeparator{default}{.\enspace}` (:41) is the default separator
  // ("Program 1. …" for a float.sty type, where amsart alone prints float.sty's "Program 1: …"; the `\enspace` the space
  // amsart's own format has, ams_support_sty.rs); any other class here takes caption3.sty:787
  // `\SetCaptionDefault{labelseparator}{colon}` (the KOMA, memoir and beamer stand-ins default to ": " as well).
  // Caption replaces the class's `\@makecaption` (`\lx@makecaption`, latex_constructs_rust_only.rs) with its own, in
  // that separator, so a newfloat type's caption and a listing's are "Listing 1: …", not IEEEtran's "Listing 1. …";
  // caption's kernel alone keeps the class's (`\lx@caption@kernel@only`, which a later full load clears). Guards
  // `perfect_kernel_batch78y::{ieeetran_caption_yields_to_caption, caption_settings_reach_a_listing,
  // caption_under_an_ams_class_closes_every_type_with_a_period}`.
  if is_defined("\\@captionheadfont") {
    RawTeX!(r"\DeclareCaptionLabelSeparator{default}{. }\long\def\lx@caption@makecaption#1#2{\lx@tag[][. ]{\lx@fnum@@{#1}}#2}");
    AssignValue!(CAPTION_DEFAULT_LABELSEP => "default", Scope::Global);
  } else {
    RawTeX!(r"\long\def\lx@caption@makecaption#1#2{\lx@tag[][: ]{\lx@fnum@@{#1}}#2}");
    AssignValue!(CAPTION_DEFAULT_LABELSEP => "colon", Scope::Global);
  }
  RawTeX!(r"\AtBeginDocument{\@ifundefined{lx@caption@kernel@only}{\let\lx@makecaption\lx@caption@makecaption}{}}");
  // caption.sty:243,270 `\let\@makecaption\caption@makecaption`, the TeX-level `\@makecaption` a `cmd/@makecaption` hook
  // patches; its body has no shorthand character (latex.ltx's `>\hsize` under babel-spanish erred: asmeconf.cls:598-604,
  // 2401.04032). A direct caller (xtab.sty:63 `\ST@caption`, captcont.sty:84, a document's own call) gets caption's
  // format, not the class's (caption3.sty:1488-1506 `\caption@@make`): the label, caption's separator and the text
  // (not its fonts, row CAPTIONDIRECTFONT), one line centred (`singlelinecheck`), else a paragraph, in
  // article.cls:480-489's shape.
  RawTeX!(r"\long\def\caption@makecaption#1#2{\lx@caption@direct@make{#1}{#2}}
\long\def\lx@caption@direct@make#1#2{\vskip\abovecaptionskip\sbox\@tempboxa{#1\lx@caption@direct@lsep#2}%
\ifdim\wd\@tempboxa>\hsize #1\lx@caption@direct@lsep#2\par
\else\global\@minipagefalse\hb@xt@\hsize{\hfil\box\@tempboxa\hfil}\fi\vskip\belowcaptionskip}
\def\lx@caption@let@makecaption{\global\let\@makecaption\caption@makecaption}
\def\lx@caption@full@load{\@ifundefined{lx@caption@kernel@only}{}%
  {\global\let\lx@caption@kernel@only\@undefined\lx@caption@let@makecaption}}");
  // (the separator the type's `labelsep=` names, else caption's default for the class; a caller outside a float,
  // xtab's, takes the general setting, where caption's xtab support types it `table`: caption.sty:1391-1411, row
  // CAPTIONDIRECTTYPE)
  DefMacro!("\\lx@caption@direct@lsep", sub[_args] {
    let captype = T_CS!("\\@captype");
    let ty = if has_meaning(&captype) { do_expand(captype)?.to_string() } else { String::new() };
    let default = || match lookup_string(CAPTION_DEFAULT_LABELSEP) {
      d if d.is_empty() => "colon".to_string(),
      d => d,
    };
    let separator = caption_setting(ty.trim(), "labelsep").filter(|s| s != "default").unwrap_or_else(default);
    let cs = s!("\\caption@lsep@{separator}");
    if is_defined(&cs) {
      return Ok(Tokens!(T_CS!(&cs)));
    }
    Error!("undefined", &separator, &s!("Undefined label separator `{separator}'"));
    Ok(Tokens!(T_CS!(&s!("\\caption@lsep@{}", default()))))
  });
  // (caption's first full load lets it here; one after caption's kernel alone, `\lx@caption@full@load`)
  if !is_defined("\\lx@caption@kernel@only") {
    RawTeX!(r"\lx@caption@let@makecaption");
  }
  // caption3.sty:830-836 `\DeclareCaptionFont[<package>]{name}{code}`: `\caption@font@<name>`, a one-argument macro
  // (the value of `name=value`, as `color=blue`) a font option (`font=`, `labelfont=`, `textfont=`) runs
  // (`caption_font_tokens`). The predefined ones, caption3.sty:860-950 and :1365-1375; the spacing ones are layout.
  // Perl's no-op (caption.sty.ltxml:73) keeps every caption font out (KNOWN_PERL_ERRORS #795).
  RawTeX!(r"\def\DeclareCaptionFont{\@ifnextchar[\lx@caption@declfont{\lx@caption@declfont[]}}
\def\lx@caption@declfont[#1]#2#3{\expandafter\long\expandafter\def\csname caption@font@#2\endcsname##1{#3}}
\DeclareCaptionFont{normalcolor}{\normalcolor}\DeclareCaptionFont{color}{\color{#1}}%
\DeclareCaptionFont{normalfont}{\normalfont}\DeclareCaptionFont{up}{\upshape}\DeclareCaptionFont{it}{\itshape}%
\DeclareCaptionFont{sl}{\slshape}\DeclareCaptionFont{sc}{\scshape}\DeclareCaptionFont{md}{\mdseries}%
\DeclareCaptionFont{bf}{\bfseries}\DeclareCaptionFont{rm}{\rmfamily}\DeclareCaptionFont{sf}{\sffamily}%
\DeclareCaptionFont{tt}{\ttfamily}\DeclareCaptionFont{tiny}{\tiny}\DeclareCaptionFont{scriptsize}{\scriptsize}%
\DeclareCaptionFont{footnotesize}{\footnotesize}\DeclareCaptionFont{small}{\small}%
\DeclareCaptionFont{normalsize}{\normalsize}\DeclareCaptionFont{large}{\large}\DeclareCaptionFont{Large}{\Large}%
\DeclareCaptionFont{LARGE}{\LARGE}\DeclareCaptionFont{huge}{\huge}\DeclareCaptionFont{Huge}{\Huge}%
\DeclareCaptionFont{smaller}{}\DeclareCaptionFont{larger}{}\DeclareCaptionFont{none}{}%
\DeclareCaptionFont{normal}{\normalcolor\normalfont\normalsize}\DeclareCaptionFont{default}{}%
\DeclareCaptionFont{hypersetup}{}\DeclareCaptionFont{sansmath}{}\DeclareCaptionFont{singlespacing}{}%
\DeclareCaptionFont{stretch}{}\DeclareCaptionFont{onehalfspacing}{}\DeclareCaptionFont{doublespacing}{}");
  // caption3.sty:701-711 `\DeclareCaptionFormat*?{name}[short]?{code}`: the
  // star and the optional must be consumed too — a 2-arg no-op left the
  // starred form's `{code}` with its `#1#2#3` in the stream (nostarch.cls:856;
  // Perl's `{}{}` no-op fails the same way). The declaration itself has no
  // rendering here (captions are structural).
  DefMacro!("\\DeclareCaptionFormat OptionalMatch:* {} [] {}", "");
  // caption3.sty L432: `\DeclareCaptionTextFormat{name}{body}` — sibling
  // of `\DeclareCaptionFormat` for text-only caption-format definers.
  // caption3.sty:787-799 `\DeclareCaptionTextFormat{name}{code}`: `\caption@textformat@<name>`, applied to the caption
  // text (`textformat=`, `caption_format_tokens`); `simple` and `period` predefined. caption3's `empty` keeps only the
  // text's `\label` (:792-797), done by `caption_format_tokens`. Perl's no-op dropped the period (KNOWN_PERL_ERRORS #795).
  RawTeX!(r"\def\DeclareCaptionTextFormat#1#2{\expandafter\long\expandafter\def\csname caption@textformat@#1\endcsname##1{#2}}
\DeclareCaptionTextFormat{simple}{#1}\DeclareCaptionTextFormat{period}{#1.}");
  // caption3.sty L955-959: `\DeclareCaptionJustification[<pkg>]{<name>}{<body>}`
  // defines `\caption@justification@<name>` (the body) AND lets
  // `\caption@hj@<name>` equal it. The `\caption@hj@<name>` macros are
  // probed by other packages — notably floatrow.sty L1169
  // (`\@ifundefined{caption@hj@#1}` for `objectset=centering`/`raggedright`);
  // a pure no-op leaves them undefined → `Package floatrow Error: Undefined
  // object setting` (witness 1504.02564, 1608.07117, 1704.01862,
  // 1708.07230, 1712.06479). Faithfully define `\caption@hj@<name>` to the
  // body (collapsing caption3's justification@→hj@ \let into one \@namedef).
  // The optional `[<pkg>]` arg (caption3 L1361 `[ragged2e]{Justified}{...}`)
  // is consumed and ignored — it only triggers package-autoload, moot here.
  RawTeX!(r"\def\DeclareCaptionJustification{\@ifnextchar[\lx@caption@decljust@opt{\lx@caption@decljust@opt[]}}");
  RawTeX!(r"\def\lx@caption@decljust@opt[#1]#2#3{\@namedef{caption@hj@#2}{#3}\@namedef{caption@justification@#2}{#3}}");
  // Seed the standard justifications caption3.sty declares at load time
  // (L964-969, and ragged2e's L1361-1364) so they exist even when a paper never re-declares them.
  RawTeX!(r"\DeclareCaptionJustification{justified}{}%
\DeclareCaptionJustification{centering}{\centering}%
\DeclareCaptionJustification{centerfirst}{\centering}%
\DeclareCaptionJustification{centerlast}{\centering}%
\DeclareCaptionJustification{raggedleft}{\raggedleft}%
\DeclareCaptionJustification{raggedright}{\raggedright}%
\DeclareCaptionJustification[ragged2e]{Justified}{\justifying}%
\DeclareCaptionJustification[ragged2e]{Centering}{\Centering}%
\DeclareCaptionJustification[ragged2e]{RaggedLeft}{\RaggedLeft}%
\DeclareCaptionJustification[ragged2e]{RaggedRight}{\RaggedRight}");
  // caption3.sty:221-236: \DeclareCaptionOption delegates to \define@key{caption}
  // bicaption.sty:71-76 uses \DeclareCaptionOption{bi-swap}[1]{\caption@set@bool\bicaption@ifswap{#1}}
  // The star only undefines the key at the end of the declaring package (`\caption@teststar
  // \caption@declareoption\AtEndOfPackage\@gobble`); the binding's star branch gobbled its own
  // helper, leaving the key name and code in the document (KPE #374). A declared key is
  // recorded (`\lx@caption@declared`) so `\captionsetup` runs its code, as caption's does.
  RawTeX!(
    r"\def\DeclareCaptionOption{\@ifstar{\caption@decl@opt}{\caption@decl@opt}}%
\def\caption@decl@opt#1{\lx@caption@declared{#1}\define@key{caption}{#1}}%
\def\DeclareCaptionOptionNoValue{\@ifstar{\caption@decl@opt@noval}{\caption@decl@opt@noval}}%
\def\caption@decl@opt@noval#1#2{\lx@caption@declared{#1}\define@key{caption}{#1}[]{#2}}%
\providecommand*\bicaption@ifswap{\@secondoftwo}%
\providecommand*\bicaption@ifslc{\@firstoftwo}"
  );
  def_macro_noop("\\DeclareCaptionPackage{}")?;
  // caption3.sty internals that user code or extension packages
  // (e.g. caption-style extensions, fltrace, ccaption) sometimes
  // reach for. All no-ops — caption-package internals are
  // typesetting-only and have no body-content effect:
  //   * `\SetCaptionDefault{name}{body}` — set default value for
  //     a named caption option (5 R-stage papers).
  //   * `\caption@ifundefined{cs}{then}{else}` — internal version
  //     of `\@ifundefined`. Treat as undefined (always run `\else`).
  //   * `\caption@ExecuteOptions[opt-list]` — internal option-
  //     execution helper. No-op.
  // caption3.sty:446-457 `\SetCaptionDefault{name}{value}` →
  // `\caption@@set{name}{name@default}{value}` (:443-445) = define
  // `\caption@<name>@default` as `\caption@<name>@<value>`. bicaption.sty:92
  // `\SetCaptionDefault{biseparator}{none}` must bind
  // `\caption@biseparator@default`, or :132 `\caption@set{biseparator}
  // {default}` raises "Undefined biseparator `default'" (shtthesis).
  // The `*`-form (`\edef`), `\caption@maparg` aliasing, `\caption@checkdecl`
  // and the `\@onlypreamble` restriction (:448) are omitted (keyword values only). Guard:
  // `perfect_kernel_batch56::setcaptiondefault_binds_the_default`.
  RawTeX!(r"\def\SetCaptionDefault#1#2{\expandafter\def\csname caption@#1@default\expandafter\endcsname\expandafter{\csname caption@#1@#2\endcsname}}");
  // caption3.sty:67-75: \caption@ifundefined\cs{then:undefined}{else:defined}
  // bicaption.sty:379 calls \caption@ifundefined\caption@LT@setup{\providecommand*\caption@LT@setup{}}
  RawTeX!(
    r"\newcommand*\caption@ifundefined[1]{%
  \ifdefined#1%
    \ifx#1\relax \expandafter\expandafter\expandafter\@firstoftwo
    \else \expandafter\expandafter\expandafter\@secondoftwo \fi
  \else \expandafter\@firstoftwo \fi}"
  );
  // caption3.sty:130-139: boolean option setter
  // bicaption.sty:76 calls \caption@set@bool\bicaption@ifswap{#1}
  RawTeX!(
    r"\def\caption@set@bool#1#2{%
  \caption@ifinlist{#2}{1,true,yes,on}%
    {\let#1\@firstoftwo}%
    {\let#1\@secondoftwo}}
\def\caption@ifinlist#1#2#3#4{%
  \in@{,#1,}{,#2,}\ifin@#3\else#4\fi}
\def\caption@ExecuteOptions#1#2{\caption@setkeys{#1}{#2}}
\def\caption@Error#1{\PackageError{caption}{#1}{}}"
  );
  // caption.sty L184-185 call these as part of package-init bootstrap of
  // the caption3 backend (`\caption@SetupOptions{caption}{\caption@setkeys...}`
  // / `\caption@ProcessOptions*{caption}`). Our binding intercepts
  // caption.sty before caption3.sty raw-loads, so these caption3
  // internals are undefined. No-op stubs are safe — option setup is
  // typesetting-only, and `\captionsetup` (handled above) already
  // stores keyvals as `CAPTION_<key>` state regardless of this
  // bootstrap chain. Witness clusters: ~5 R-stage papers each.
  def_macro_noop("\\caption@SetupOptions{}{}")?;
  // caption3.sty:399: its options processing ends by marking them processed, leaving `\@curroptions` as it was.
  DefMacro!("\\caption@ProcessOptions OptionalMatch:* {}", sub[_args] {
    key_options_processed()?;
    Ok(Tokens::default())
  });
  // \caption@IfPackageLoaded{pkg}[date]{body}{else} (caption.sty L700-702
  // + L703-708). caption.sty self-registers conditional adapters for
  // float / hyperref / longtable / ... — our XML pipeline doesn't need
  // any of those adapters, so always take the `else` branch as if the
  // package is not loaded.
  DefMacro!("\\caption@IfPackageLoaded{}[]{}{}", "#4");
  def_macro_noop("\\caption@@IfPackageLoaded{}[]{}{}")?;
  // caption3.sty L564: \DeclareCaptionBox{name}{body} defines a
  // "caption@box@<name>" macro via \@namedef. We don't render caption
  // box layouts; gobble both args.
  def_macro_noop("\\DeclareCaptionBox{}{}")?;
  // caption3.sty L573: \DeclareCaptionListFormat{name}{body}
  def_macro_noop("\\DeclareCaptionListFormat{}{}")?;
  // caption3.sty:1595 `\providecommand*\caption@prepareslc{}` — an empty
  // hook that other packages extend (hep-bibliography.sty:108
  // `\g@addto@macro\caption@prepareslc{…}` under `\AtBeginDocument`; the 9
  // hep-* docs). The emulation stands in for caption3.sty, so it carries the
  // hook. Guard: `perfect_kernel_batch54::caption_prepareslc_hook_is_defined`.
  DefMacro!("\\caption@prepareslc", "");

  // caption3 internals used by raw-loaded sibling packages like
  // floatrow.sty. Real `\caption@setkeys [opt] {family} {kvs}` calls
  // `\setkeys{family}{kvs}` with caption-specific error handling
  // (caption3_2020-10-26.sty L337-360). Stub to a plain `\setkeys`
  // — drops the optional error-handler context but preserves
  // keyval-processing semantics. Witness cluster: papers using
  // `\usepackage{floatrow}` which raw-loads its body containing
  // `\caption@setkeys{...}{...}` calls.
  DefMacro!("\\caption@setkeys[]{}{}", "\\setkeys{#2}{#3}");
  // `\undefine@key` removes a keyval. Real keyval.sty defines it
  // post-2018; xkeyval too. Both Perl LaTeXML's keyval.sty.ltxml
  // hand-port and our Rust binding pre-date that and don't include
  // it. Stub as a no-op — keyval removal is mostly an authoring
  // hygiene issue; missing it means stale keys linger but no
  // tokenization breakage. Witness: same floatrow chain.
  def_macro_noop("\\undefine@key{}{}")?;

  // caption3.sty:54-65: `\bothIfFirst{a}{b}` is `ab` unless `a` EXPANDS to nothing (`\protected@xdef`, then `\ifx`
  // against `\@empty`). A label format's name argument is `\ifcsname <type>name\endcsname…\fi`
  // (`\lx@caption@fnum`), empty for a type with no name: tested as tokens it gave `labelformat=simple` a leading
  // no-break space, " (a)" (2502.11752's `\captionof{subtable}` panels; Perl's `IsEmpty` test,
  // caption.sty.ltxml:81-87, does not expand either).
  RawTeX!(r"\def\bothIfFirst#1#2{\caption@bothif{#1}{#1#2}}
\def\bothIfSecond#1#2{\caption@bothif{#2}{#1#2}}
\def\caption@bothif#1#2{\begingroup\let\inputencoding\@gobble\protected@xdef\caption@tempa{#1}\endgroup\ifx\caption@tempa\@empty\else#2\fi}");

  // caption3.sty:1048-1051: caption hook definitions.
  // bicaption.sty:128 appends to \caption@beginhook with \g@addto@macro.
  RawTeX!(r"\def\caption@beginhook{}");
  RawTeX!(r"\def\caption@endhook{}");
  RawTeX!(r"\def\AtBeginCaption#1{\g@addto@macro\caption@beginhook{#1}}");
  RawTeX!(r"\def\AtEndCaption#1{\g@addto@macro\caption@endhook{#1}}");

  // caption.sty:1208: \caption@LT@setup for longtable integration.
  // bicaption.sty:386 patches \caption@LT@setup with \g@addto@macro.
  RawTeX!(r"\def\caption@LT@setup{}");

  // caption.sty:600: \caption@dblarg duplicates single argument [arg]{arg}.
  // bicaption.sty:261,265,361,365 uses \caption@dblarg.
  RawTeX!(r"\def\caption@dblarg{\@dblarg}");

  // caption.sty:300-320 `\caption@settype{type}` — the internal a caption-aware
  // package calls to declare the float type of the box it builds (wrapstuff.sty
  // :2382-2384, with `\caption@clearmargin` and `\caption@setoptions{wrap type}`;
  // latex-via-exemplos' ex15-wrapstuff). Its effect in this model is
  // `\@captype` (caption.sty:313 `\let\@captype\caption@tempa`, after an `\edef`);
  // the margin reset (:751) and the per-type option set (caption3.sty:326) are
  // typographic (`\caption@setoptions` is the existing no-op below). Undefined
  // here, the raw package's calls stood as errors and the caption lost its type. It also
  // clears a pending continuation and makes the type the current float's (:302,
  // `\caption@clrflags`; `\lx@caption@settype`, `latex_constructs::begin_float_continuation`).
  // Its `\caption@@settype{}` runs the main type's hook (caption.sty:314, `\caption@typehook`), as a sub-type runs
  // `\caption@subtypehook` (`run_caption_subtype_hook`) — here only via `type=`, `\setcaptiontype` and the packages
  // calling it: a float's own `\caption@xfloat` → `\caption@settype` (caption.sty:273) is not bound, and current
  // caption.sty neither defines nor adds to `\caption@typehook` (only its rollback copies, `caption_2019-09-01.sty:831`).
  RawTeX!(r"\def\caption@settype#1{\edef\@captype{#1}\expandafter\lx@caption@settype\expandafter{\@captype}\@nameuse{caption@typehook}}");
  DefPrimitive!("\\lx@caption@settype{}", sub[(float_type)] {
    engine::latex_constructs::begin_float_continuation(&float_type.to_string());
  });
  RawTeX!(r"\def\caption@clearmargin{}");
  // Common internal hooks from caption.sty / caption3.sty
  RawTeX!(r"\def\caption@beginex@hook{}");
  RawTeX!(r"\def\caption@xfloat@hook{}");
  RawTeX!(r"\def\caption@xdblfloat@hook{}");
  // caption.sty:639 `\caption@subtypehook`: what entering a sub-type runs (`\caption@@settype{sub}`, :314). Its own
  // body is modelled by the bindings (the sub-float's counter, list entry and options); what packages add to it runs
  // (`run_caption_subtype_hook`) — the kernel's first aid for subcaption v1.6b (`\let\ltx@label\label`,
  // latex2e-first-aid-for-external-files.ltx:197-201), zref-clever's `subref` property (zref-clever.sty:5692-5695), a
  // paper's own caption copy. Undefined, each `\g@addto@macro` on it was an Error (lipics-v2021 on TL 2026).
  RawTeX!(r"\def\caption@subtypehook{}");
  RawTeX!(r"\def\caption@calcmargin@hook{}");
  // caption.sty:496-536 `\continuedfloat[*]` (`\ContinuedFloat`): the float continues the one
  // stepped before it — the same number, the sub-float letters going on — its parts counted in
  // `continuedfloat`, whose `\@alph` value suffixes the ids (caption's `\theH<type>` append,
  // :530-532) while `\thecontinuedfloat` (empty by default) suffixes the number. caption
  // suppresses the float counter's next step (`\caption@setcontinued`, :192, then
  // `\caption@@refcounter`, :557-568): the kernel's `step_float_counter` keeps the number, and runs `\lx@float@stepped` on every
  // real step of the current float's own counter (caption's `\caption@reset@continuedfloat`,
  // :501-503, :577-579).
  // Perl's binding is a no-op (caption.sty.ltxml:91; KNOWN_PERL_ERRORS #362).
  // Witness 2605.17685; repro captions-floats/continuedfloat_keeps_the_number_and_the_letters.
  RawTeX!(r"\newcounter{continuedfloat}\let\c@ContinuedFloat\c@continuedfloat
\def\thecontinuedfloat{\theContinuedFloat}\let\theContinuedFloat\@empty
\providecommand\l@addto@macro[2]{\edef#1{\unexpanded\expandafter{#1#2}}}
\newcommand*\continuedfloat@captype{??}
\def\lx@float@stepped#1{\xdef\continuedfloat@captype{#1}\global\c@continuedfloat\z@}
\def\lx@caption@addto@continued#1{\expandafter\l@addto@macro\csname the#1\endcsname\thecontinuedfloat
  \@ifundefined{the#1@ID}{}{\expandafter\l@addto@macro\csname the#1@ID\endcsname{\@alph\c@continuedfloat}}}
\def\continuedfloat{\@ifstar{\lx@caption@continuedfloat*}{\lx@caption@continuedfloat}}
\def\ContinuedFloat{\continuedfloat}");
  DefPrimitive!("\\lx@caption@continuedfloat OptionalMatch:*", sub[(star)] {
    // `\caption@iftype` (caption.sty:514-518): the float's `\@captype`, or the `type` a
    // `\captionsetup{type=…}` declared (as `\maybe@@generic@caption` reads it).
    let captype = if has_meaning(&T_CS!("\\@captype")) {
      do_expand(T_CS!("\\@captype"))?.to_string()
    } else {
      lookup_string("CAPTION_type")
    };
    if captype.is_empty() {
      Error!("unexpected", "\\continuedfloat", "\\continuedfloat outside float");
    } else {
      if star.is_some() {
        // `\continuedfloat*` (:516): the float steps now, a new number, then continues.
        engine::latex_constructs::step_float_counter(&captype)?;
      }
      continue_float(&captype, true)?;
    }
  });
  // caption.sty:535-536, called by subfig's `\ContinuedFloat` (subfig.sty:581-590), which steps
  // the counter back itself and restores its sub-counter from `sub<type>@save`. Witness 2605.17685.
  DefPrimitive!("\\caption@ContinuedFloat{}", sub[(captype)] {
    continue_float(&captype.to_string(), false)?;
  });
  // caption.sty:537-550 `\nextfloat[*]`: the captions after it count as a new float's (2202.03356), a continued
  // float's as the next one that continues it.
  DefPrimitive!("\\nextfloat OptionalMatch:*", sub[_args] {
    if !has_meaning(&T_CS!("\\@captype")) {
      Error!("unexpected", "\\nextfloat", "\\nextfloat outside float");
      return Ok(Vec::<Digested>::new());
    }
    engine::latex_constructs::clear_caption_flags();
    if lookup_bool(CONTINUED) {
      continue_float(&do_expand(T_CS!("\\@captype"))?.to_string(), true)?;
    }
    Ok(Vec::<Digested>::new())
  });
  def_macro_noop("\\ProcessOptionsWithKV{}")?;

  def_macro_noop("\\captionfont")?;
  def_macro_noop("\\captionsize")?;

  DefRegister!("\\captionparindent"  => Dimension::new(0));
  DefRegister!("\\captionindent"     => Dimension::new(0));
  DefRegister!("\\captionhangindent" => Dimension::new(0));
  DefRegister!("\\captionmargin"     => Dimension::new(0));
  DefRegister!("\\captionwidth"      => Dimension::new(0));

  // Override \caption to support \caption* (starred form)
  // caption.sty:454-487 `\captionbox[list]{caption}[width][inner]{content}`
  // — content with its caption in a box (below by default). Same idiom as
  // subcaption's `\subcaptionbox`; the width/inner position are layout only.
  // Witness tikz-mirror-lens (both bindings lacked it).
  // caption.sty's `\newcommand*` leaves a `\captionbox` already defined alone (caption3 defines none): ws-jmrr.cls:675's
  // `\newbox\captionbox`, which its `\tbl` measures (`\ifdim\wd\captionbox<…`), stays the class's box under
  // `\usepackage[caption=false]{subfig}` and floatrow, which load caption3 alone (2303.09686: "Expected a relational
  // token … \begingroup" at each `\tbl`).
  if !is_defined("\\captionbox") {
    DefMacro!("\\captionbox []{}[][]{}",
      "\\begingroup#5\\caption{#2}\\if\\relax\\detokenize{#1}\\relax\\else\\lx@caption@addinlist{#1}\\fi\\endgroup");
  }
  DefConstructor!("\\lx@caption@addinlist{}", "", properties => sub[args] {
    let list = args[0].as_ref().map(|a| a.to_string()).unwrap_or_default();
    Ok(stored_map!("inlist" => list))
  });
  // The kernel's `\@dblarg` (KNOWN_PERL_ERRORS #468; caption.sty's `\caption` keeps latex.ltx's): a
  // package's `\let\@caption` to a `#1[#2]#3` macro finds its `[` (cond-mat0307356).
  // `\lx@caption@where`: where `position=auto` puts it (issue #787).
  DefMacro!("\\caption@caption",
    r"\lx@caption@where{}\lx@caption@fixposition\lx@donecaptiontrue\@ifundefined{@captype}{\maybe@@generic@caption}{\@ifstar{\@scaption}{\lx@caption@step\expandafter\@dblarg\expandafter{\expandafter\@caption\expandafter{\@captype}}}}"
  );
  Let!("\\caption", "\\caption@caption");
  Let!("\\caption@subcaption", "\\caption@caption");
  // caption.sty:213-235: the starred caption is made through `\caption@setfloatcapt` too, and by the full
  // `\caption@make` with the label suppressed (`\ifcaption@star`, caption3.sty:1686-1715): the caption's fonts and
  // text format apply to its text (`\lx@format@scaption@@`), from `\normalsize` (caption.sty:226).
  DefMacro!("\\@scaption{}",
    "\\lx@setfloatcapt{\\begingroup\\normalsize\\lx@caption@options\\lx@@caption{\\expandafter\\lx@format@scaption@@\\expandafter{\\@captype}{#1}}\\endgroup}");

  // \captionof — fake a caption in any context.
  //
  // Perl caption.sty.ltxml L110-115 routes through the `CAPTION_type` state
  // value set by `\captionsetup{type=…}`: when the author has declared a
  // float type, `\maybe@@generic@caption` expands to `\@captionof{type}`
  // so the caption digests inside the proper environment; otherwise it
  // falls through to `\@@generic@caption`. Rust previously hardcoded the
  // fallback, silently dropping the captionsetup type.
  DefMacro!("\\maybe@@generic@caption", sub[_args] {
    if let Some(Stored::String(t)) = lookup_value("CAPTION_type") {
      let ty = with(t, |s| s.to_string());
      if !ty.is_empty() {
        let mut out = vec![T_CS!("\\@captionof"), T_BEGIN!()];
        out.extend(ExplodeText!(&ty));
        out.push(T_END!());
        return Ok(Tokens::new(out));
      }
    }
    // The inline caption formats nothing: `\lx@caption@where`'s mark is dropped here, not left to the next caption.
    take_caption_auto();
    Ok(Tokens!(T_CS!("\\@@generic@caption")))
  });
  // caption.sty:389-391: `\captionof` is `\caption@of`, `\setcaptiontype*{<type>}` then the
  // caption — the type's continuation state set (`\lx@caption@settype`) before the float
  // `\@captionof@` wraps the caption in, whose begin then opens nothing (`begin_float`, the
  // `\lx@caption@wrapper` one-shot) and sets `\@captype` inside its own group, as Perl's
  // `beforeFloat`. Not `\caption@settype` here: `\@captype` would stay set in the enclosing float,
  // whose `after_float` then rescues the other type's counters — a figure with `\caption` and a
  // `\captionof{table}` lost its number and every later figure and table shifted (2605.19656,
  // 2605.20199; guard `perfect_kernel_gemini::captionof_in_a_float_keeps_the_float_type`). A typed
  // `\caption` (`\maybe@@generic@caption`) reaches `\@captionof` with the type
  // `\captionsetup{type=…}` set, and sets none itself, as caption's `\caption`.
  DefMacro!("\\captionof", "\\lx@caption@where{of}\\@ifstar{\\lx@caption@of\\@scaptionof}{\\lx@caption@of\\@captionof}");
  // The type is expanded once, as `\caption@@settype`'s `\edef` (caption.sty:309).
  // Outside a float the type stays set in the current group, as `\setcaptiontype*` leaves `\@captype` (caption.sty:391),
  // so a later bare `\caption` there is a caption of that type (`\captionof{figure}`, then a `\caption` in a minipage:
  // 2206.08980, 2508.21533): `\lx@caption@of@after`, run after the caption's wrapper group. Inside a float
  // (`lx@in@float`, as sect09.rs's caption properties test it) the type stays the float's own (above). Every
  // `\captionof` outside a float sets it anew, so a `\captionof{table}` after a `\captionof{figure}` leaves `table`.
  // Guard `perfect_kernel_batch73b::captionof_leaves_the_type_outside_floats`.
  DefMacro!("\\lx@caption@of@set@after{}", sub[(ty)] {
    if lookup_bool("lx@in@float") {
      return Ok(TokenizeInternal!(r"\let\lx@caption@of@after\relax"));
    }
    let mut out = vec![T_CS!("\\def"), T_CS!("\\lx@caption@of@after"), T_BEGIN!(), T_CS!("\\def"),
      T_CS!("\\@captype"), T_BEGIN!()];
    out.extend(ty.unlist());
    out.extend([T_END!(), T_END!()]);
    Ok(Tokens::new(out))
  });
  // A sub-type is refused (caption.sty:346-352 `\caption@checktype`, through `\caption@@settype`): "Should not be used
  // with subtype `subfigure'", the type left as it was, and the caption made by `\caption` (`\caption*` for the starred
  // form, caption.sty:389-391) — of the enclosing float's type, or a sub-caption in a `{subfigure}`. Wrapped in the
  // sub-type's own environment, the caption's internals were read as that environment's width and, in a TikZ
  // `\node`, cascaded mode errors that emptied the figure and lost the text after it (2008.05535: 30 errors, pdflatex
  // 2). The `\caption@settype` caption.sty runs inside a sub-float, "<type> inside <subtype>" (caption.sty:655-656), is
  // not modelled: a refused sub-type there gives this message, one error as there. A sub-type is caption's own
  // (`\caption@subtypelist`) or a sub-float subfig's `\newsubfloat` made (`\sf@counterlist`, caption.sty:348): with
  // caption and subfig, `\captionof{subfigure}{First}` in a minipage is "Figure 1: First", not panel (a) before the
  // real `\subfloat` (1506.06268). Outside any float (`\@captype` undefined) the `\caption` it falls back to is
  // caption.sty's `\caption@OutsideFloat\caption\caption@withoptargs\@gobbletwo` (:200-207): a second error, and the
  // text dropped (it printed "CCCLone" glued to the box's text; 1801.09806's "Bounds for y", 8 errors as pdflatex).
  // Guards `perfect_kernel_batch77s::captionof_subtype_is_refused`,
  // `perfect_kernel_batch77s::captionof_subfig_subfloat_is_refused`.
  RawTeX!(r"\def\lx@caption@of#1#2{\edef\lx@caption@of@type{#2}\expandafter\lx@caption@of@\expandafter{\lx@caption@of@type}#1}
\def\lx@caption@of@#1#2{\caption@ifdefined@subtype{#1}\@firstoftwo{\caption@ifin@list\sf@counterlist{#1}}{\caption@Error{Should not be used with subtype `#1'}\lx@caption@of@refused#2}{\lx@caption@of@set@after{#1}\lx@caption@settype{#1}#2{#1}}}
\def\lx@caption@of@refused#1{\@ifundefined{@captype}{\caption@Error{\string\caption\space outside float}\lx@caption@gobble}{\ifx#1\@scaptionof\expandafter\lx@caption@of@refused@star\else\expandafter\caption\fi}}
\def\lx@caption@of@refused@star{\caption*}
\def\lx@caption@gobble{\@ifnextchar[\lx@caption@gobble@opt\@gobble}
\def\lx@caption@gobble@opt[#1]{\lx@caption@gobble}
\let\lx@caption@of@after\relax");
  // caption.sty:288-298 `\setcaptiontype[*]{type}[options]`: `\caption@settype`, in the group it
  // stands in (the options are typographic, `\caption@setoptions` a no-op here). 2605.20199's
  // figure sets its type back after a `\captionof{table}`.
  DefMacro!("\\setcaptiontype OptionalMatch:* {}[]", "\\caption@settype{#2}");
  // `\@captionof@`'s wrapper float: its begin is not a new type (`begin_float`, one-shot) — and
  // cleared after its `\end` whether or not the begin reached a float (an undefined or non-float
  // environment), so it cannot skip a later float's type. Guard
  // `perfect_kernel_batch56::continuedfloat_captionof_wrapper_does_not_leak`.
  DefPrimitive!("\\lx@caption@wrapper", {
    assign_value("lx@float@captionof", true, Some(Scope::Global));
  });
  DefPrimitive!("\\lx@caption@wrapper@done", {
    assign_value("lx@float@captionof", false, Some(Scope::Global));
  });
  DefMacro!("\\@captionof{}[]{}", r"\lx@ifnext@label{\@captionof@postlabel{#1}{#2}{#3}}{\@captionof@{#1}{#2}{#3}}");
  // cleveref's `\label[type]{key}` after `\captionof`: the optional type is read and goes on as `\lx@label@type`, the
  // key is the label — as `\@caption@postlabel` does (the mechanism of 2404.11739; OXIDIZED_DESIGN #552). Guard
  // `perfect_kernel_batch65m::cleveref_label_type_after_caption`.
  DefMacro!("\\@captionof@postlabel{}{}{} Token [] Semiverbatim", sub[(captype, short, caption, _label, ty, key)] {
    let mut tokens = vec![T_CS!("\\@captionof@")];
    for arg in [captype, short] {
      tokens.push(T_BEGIN!());
      tokens.extend(arg.unlist());
      tokens.push(T_END!());
    }
    tokens.push(T_BEGIN!());
    tokens.extend(caption.unlist());
    tokens.extend(engine::latex_constructs::typed_label(T_CS!("\\label"), ty, key));
    tokens.push(T_END!());
    Tokens::new(tokens)
  });
  // Perl wraps the caption in the named environment — "it isn't necessarily IN
  // a figure or any float, so we'll wrap it in an otherwise empty one!"
  // (`caption.sty.ltxml` L124-125) — and that is FATAL when the environment
  // reads its body verbatim. `\captionof{lstlisting}{…}` expands to
  // `\begin{lstlisting}…\end{lstlisting}`, but listings scans the raw INPUT for
  // its terminator, never the token stream, so it finds no `\end{lstlisting}`
  // and swallows the rest of the file: the document tail — `\bibliography`
  // included — comes out as line-numbered listing text. Witness 2606.08339,
  // where one such line costs the whole bibliography (0 entries; 30 once this
  // construct stops running away). pdflatex renders that paper correctly, and
  // real caption.sty never opens the environment at all — `\caption@of` is
  // `\setcaptiontype*{#2}#1` (caption.sty L391), i.e. it only sets the type.
  //
  // So a verbatim-bodied type's caption is wrapped in the generic `{@float}{<type>}` instead (below),
  // in a group that sets `\@captype` to its type: `\@@add@caption@counters` steps `\@captype`, which
  // inside a figure was `figure` — "Listing 0" tagged "Figure 2" (guard
  // `perfect_kernel_gemini::captionof_verbatim_type_numbers_its_own_counter`) — and the group keeps
  // the type from the enclosing float's `after_float`. Non-verbatim types keep Perl's wrapper, since
  // that is what gives an unfloated `\captionof{figure}` its container. OXIDIZED_DESIGN #89.
  DefMacro!("\\@captionof@{}{}{}", sub[(ty, opt, text)] {
    let name = ty.to_string();
    // A verbatim-bodied type's own environment would read the rest of the input as its body, so its
    // wrapper is the kernel's generic `{@float}{<type>}` (Perl's `\@float`): a float of that type, which
    // `collapse_float` folds into a captionless figure or keeps beside a main caption — its `\label`
    // then names it (57bu re-review: in a group of its own the label fell to the section and the
    // listing's counters leaked to the next listing).
    // A type that is no environment (`\end<type>` undefined) is hosted by the environment its binding names
    // (`captionof_environment@<type>`): subfigure.sty's `subfigure` is the command `\subfigure[..][..]{..}`, which
    // `\begin{subfigure}` called with the caption's internals as its arguments (20 errors, "subfigureFirst", the
    // figure's own caption numbered "(c)"); its `{@subfigure}` panel is the sub-float, formatted as caption's own
    // caption (`\lx@caption@hosted`, `caption_format_tokens`): "(a): First" as pdflatex (2508.00020, 2605.30420,
    // KNOWN_PERL_ERRORS #999). Guard `perfect_kernel_batch77s::captionof_subfigure_sty_is_a_panel`.
    let hosted = captionof_host(name.trim())?;
    let (wrapper, wrapper_args) = if VERBATIM_BODY_ENVS.contains(&name.trim()) {
      let mut ty = vec![T_BEGIN!()];
      ty.extend(ExplodeText!(name.trim()));
      ty.push(T_END!());
      ("@float", ty)
    } else {
      (hosted.as_deref().unwrap_or(name.trim()), Vec::new())
    };
    // The type, set in a group of its own around the wrapper: as `\caption@settype`, for an
    // environment that sets none (a non-float `\captionof{myfig}`, whose two errors are then
    // pdflatex's "No counter" and "No float type"), and never past the group. Before the wrapper's
    // `\begin`, which may read arguments (`\captionof{subfigure}`: its width, 2605.30420).
    let mut out = vec![T_CS!("\\begingroup")];
    out.extend(caption_outer_type()?);
    out.extend([T_CS!("\\def"), T_CS!("\\@captype"), T_BEGIN!()]);
    out.extend(ExplodeText!(name.trim()));
    out.push(T_END!());
    out.push(T_CS!("\\lx@caption@wrapper"));
    if hosted.is_some() {
      out.push(T_CS!("\\lx@caption@hosted"));
    }
    let (begin, end) = own_environment(wrapper, ExplodeText!(wrapper), wrapper_args);
    out.extend(begin);
    // (not floated: printed where it stands, OXIDIZED_DESIGN_DIVERGENCES #1149)
    out.push(T_CS!("\\lx@float@inplace"));
    out.push(T_CS!("\\lx@caption@step"));
    out.push(T_CS!("\\@caption@"));
    for arg in [&ty, &opt, &text] {
      out.push(T_BEGIN!());
      out.extend(arg.clone().unlist());
      out.push(T_END!());
    }
    out.extend(end);
    out.push(T_CS!("\\lx@caption@wrapper@done"));
    out.push(T_CS!("\\endgroup"));
    // caption.sty's `\captionof` steps the counter in the current group: a `\label` after the wrapper names the caption's
    // float (sect11.rs `\lx@refstep@outlives@group`; 2402.05535)
    out.push(T_CS!("\\lx@refstep@outlives@group"));
    out.extend([T_CS!("\\lx@caption@of@after"), T_CS!("\\let"), T_CS!("\\lx@caption@of@after"), T_CS!("\\relax")]);
    Ok(Tokens::new(out))
  });
  // The starred form is hosted as the unstarred one (`captionof_host`): `\captionof*{subfigure}{Star}` with
  // subfigure.sty opened the undefined `{subfigure*}` (an Error and a visible `{subfigure*}` node; pdflatex: 0 errors,
  // "Star"). Guard `perfect_kernel_batch77s::captionof_star_subfigure_sty_is_a_panel`.
  DefMacro!("\\@scaptionof{}{}", sub[(ty, text)] {
    let name = ty.to_string();
    let after = [T_CS!("\\lx@caption@of@after"), T_CS!("\\let"), T_CS!("\\lx@caption@of@after"), T_CS!("\\relax")];
    let mut out = Vec::new();
    let host = captionof_host(name.trim())?;
    let env = if let Some(env) = &host {
      out.push(T_CS!("\\begingroup"));
      out.extend(caption_outer_type()?);
      out.extend([T_CS!("\\def"), T_CS!("\\@captype"), T_BEGIN!()]);
      out.extend(ExplodeText!(name.trim()));
      out.extend([T_END!(), T_CS!("\\lx@caption@wrapper"), T_CS!("\\lx@caption@hosted")]);
      ExplodeText!(env)
    } else {
      let mut env = ty.unlist();
      env.push(T_OTHER!("*"));
      env
    };
    let (begin, end) = own_environment(&Tokens::new(env.clone()).to_string(), env, Vec::new());
    out.extend(begin);
    out.extend([T_CS!("\\lx@float@inplace"), T_CS!("\\@scaption"), T_BEGIN!()]);
    out.extend(text.unlist());
    out.push(T_END!());
    out.extend(end);
    if host.is_some() {
      out.extend([T_CS!("\\lx@caption@wrapper@done"), T_CS!("\\endgroup")]);
    }
    out.extend(after);
    Ok(Tokens::new(out))
  });
  // A `\captionof` panel a binding hosts (`captionof_host`) is caption's own `\caption` of that type
  // (`caption_format_tokens`), set in the hosting group.
  DefPrimitive!("\\lx@caption@hosted", {
    assign_value("lx@caption@hosted", true, Some(Scope::Local));
  });
  // The type whose caption options are in force where a `\captionof` stands (`caption_setting`), in its group.
  DefPrimitive!("\\lx@caption@outer{}", sub[(ty)] {
    assign_value("lx@caption@outer", ty.to_string().trim().to_string(), Some(Scope::Local));
  });

  // caption3.sty:275-280 `\clearcaptionsetup*[option]{type}`; Perl's argument-less
  // (caption.sty.ltxml:130) left the type as text (KPE #316).
  def_macro_noop("\\clearcaptionsetup OptionalMatch:* []{}")?;
  // No `\rotcaption`: caption.sty redefines it only when rotating is loaded (caption.sty:1284,
  // `\caption@IfPackageLoaded{rotating}`), as a caption; rotating_sty.rs defines it. Perl's no-op
  // (caption.sty.ltxml:131) replaced rotating's, losing the caption (KPE #321).
  def_macro_noop("\\showcaptionsetup[]{}")?;

  // \caption@ifinlist{val}{csv-list}{then}{else} — caption3.sty L87.
  // Returns `then` if val matches one of the comma-separated list items,
  // else `else`. Used by floatrow (`\caption@ifinlist{#1}{0,false,no,off}{...}{...}`)
  // and by caption-key parsing. Witness 2405.18938.
  DefMacro!("\\caption@ifinlist{}{}", sub[(val, list)] {
    let v_str = val.to_string();
    let v = v_str.trim();
    let l_str = list.to_string();
    let found = l_str.split(',').any(|item| item.trim() == v);
    Ok(if found {
      Tokens!(T_CS!("\\@firstoftwo"))
    } else {
      Tokens!(T_CS!("\\@secondoftwo"))
    })
  });

  // \caption@setposition{value} — caption3.sty L1007. Sets the caption
  // position. We don't materialize caption-position logic; stub as
  // no-op so floatrow-style position setters don't crash.
  def_macro_noop("\\caption@setposition{}")?;

  // \caption@set@bool{cs}{value} — caption3.sty L131. Defines `cs` as
  // `\@firstoftwo` if value is in {1,true,yes,on}, `\@secondoftwo` for
  // {0,false,no,off}, else error. We don't model caption boolean state
  // (caption settings don't affect XML output), so stub the dispatch
  // — \let the CS to \@secondoftwo by default. Witness 2408.09623,
  // 2408.12461, 2409.01528.
  DefMacro!("\\caption@set@bool DefToken {}", sub[(cs, value)] {
    let val = value.to_string();
    let truthy = matches!(val.trim(), "1" | "true" | "yes" | "on");
    let target_name = if truthy { "\\@firstoftwo" } else { "\\@secondoftwo" };
    let_i(&cs, &T_CS!(target_name), None);
    Ok(Tokens!())
  });
  // \caption@setbool{name} — wraps caption@set@bool by building \caption@if<name>.
  DefMacro!("\\caption@setbool{}{}",
    "\\expandafter\\caption@set@bool\\csname caption@if#1\\endcsname{#2}");
  // \caption@ifbool{name} — \@nameuse{caption@if<name>} dispatch helper.
  DefMacro!("\\caption@ifbool{}", "\\@nameuse{caption@if#1}");

  // \caption@setoptions{name} (caption3.sty L325-333) — apply the
  // named option setup if defined, else do nothing. Used by floatrow
  // (line 473) and various caption-extension packages. Stub as no-op
  // since the actual option dictionary `\caption@opt@<name>` isn't
  // populated under our digestion model. Witness 2412.15378 (floatrow).
  def_macro_noop("\\caption@setoptions{}")?;
  // \caption@@make — internal caption-rendering hook used by float
  // wrappers. No-op for our XML pipeline (caption text is emitted via
  // ltx:caption regardless of formatting). Witness 2412.15378.
  DefMacro!("\\caption@@make{}{}", "#2");
  // caption3.sty:850-852 `\caption@setfont{kind}{value}` defines `\caption<kind>` from the font
  // options (font/labelfont/textfont/size); floatrow's `\flrow@setfont` (floatrow.sty:1021-1023)
  // then `\let`s its `\floatfont` to `\caption@tempa`, used by every float (:478, :775, :820-822).
  // The font itself is presentation (as `\DeclareCaptionFont` and `\captionfont` here), so the
  // macro is defined empty — its first line; the former no-op left `\caption@tempa` undefined:
  // `\floatfont` undefined and an `ltx:ERROR` in every floatrow float (kaytannollista-latexia: 120,
  // floatrow-rus, makecell-rus). Witness 2504.00326.
  DefMacro!("\\caption@setfont{}{}", "\\expandafter\\let\\csname caption#1\\endcsname\\@empty");
  // caption.sty:392-395 `\phantomcaption` is `\caption@refstepcounter\@captype` (outside a
  // float type, caption's error — nothing here): the float's counter steps and it gets its tag and
  // id, but no caption, toccaption or list entry. In a float that is the caption counters' step,
  // less the list entry (`\lx@caption@phantom@nolist`), marked as `\caption` marks it
  // (`\lx@donecaptiontrue`, sect09): a sub-float after it must not pre-increment the float's
  // counter again (2503.21681: a figure opening with `\phantomcaption` then `{subfigure}`s is
  // Figure 4 with 4a, 4b, as pdflatex, not 5a, 5b); with `\@captype` set outside one
  // (`\captionsetup{type=…}`), the counter step alone. subcaption's bare `\subfloat{…}`
  // (subcaption.sty:293-300) and subfig's (subfig.sty:348-349, :391) number a sub-float this way.
  // Was a no-op stub (witness 2503.21681). Guard
  // `perfect_kernel_gemini::bare_subfloat_has_a_phantom_caption`.
  DefMacro!("\\phantomcaption", sub[_args] {
    Ok(if !has_meaning(&T_CS!("\\@captype")) {
      Tokens!()
    } else if lookup_bool("lx@in@float") {
      Tokens!(
        T_CS!("\\lx@donecaptiontrue"),
        T_CS!("\\@@add@caption@counters"),
        T_CS!("\\lx@caption@phantom@nolist"),
        T_CS!("\\lx@phantom@subcaption")
      )
    } else {
      Tokens!(T_CS!("\\refstepcounter"), T_BEGIN!(), T_CS!("\\@captype"), T_END!())
    })
  });
  // The list entry `\@@add@caption@counters` recorded for the float, keyed exactly as it stores
  // it (`<captype>_inlist`, the captype untrimmed, latex_constructs sect09).
  DefPrimitive!("\\lx@caption@phantom@nolist", {
    let captype = do_expand(T_CS!("\\@captype"))?.to_string();
    remove_value(&s!("{captype}_inlist"));
  });
  // caption.sty:323-331 `\setcaptionsubtype[*]`: the group's captions are sub-captions (`enter_caption_subtype`), after
  // `\caption@subtypehook` ran; nothing where they are already (`\caption@ifsubtype`).
  DefPrimitive!("\\setcaptionsubtype OptionalMatch:*", sub[_args] {
    if !has_meaning(&T_CS!("\\@captype")) {
      Error!("unexpected", "\\setcaptionsubtype", "\\setcaptionsubtype outside float");
    } else if !engine::latex_constructs::in_caption_subtype() {
      let main = caption_current_type()?.unwrap_or_default();
      if let Some(refusal) = refused_subtype(&s!("sub{main}"))? {
        Error!("unexpected", "\\setcaptionsubtype", refusal);
      } else {
        engine::latex_constructs::enter_caption_subtype(&main)?;
        return run_caption_subtype_hook();
      }
    }
    Ok(Vec::<Digested>::new())
  });
  // caption.sty:633-638 `\subcaptionsetup*[<type>]{<options>}` = `\captionsetup*[sub<type>]{<options>}`: the
  // options of the sub-captions (of every type when `[<type>]` is absent: `[sub]`, which subcaption's
  // `\captionsetup[sub]` reads too). Run 340: 148 first errors (witnesses 2508.10437, 2406.09241, 2406.12144).
  DefMacro!("\\subcaptionsetup OptionalMatch:* []{}", "\\captionsetup#1[sub#2]{#3}");
  // caption.sty:396-413 `\captionlistentry*[<type>]{<entry>}`: the list-of entry of a float that has no
  // `\caption`; unstarred it steps the counter as a caption would (`\caption@refstepcounter`, :402-410),
  // so a `\label` after it refers to the float. In a float that is `\phantomcaption`'s step keeping the
  // float's list entry (an `[<type>]` steps that counter, as `\caption@refstepcounter@`); starred, only
  // the entry. The entry's text is the List of Figures' only and has no place in the document (the
  // list is built from the floats). Outside a float with no `[<type>]`, caption's
  // `\caption@OutsideFloat` error. In subcaption a sub-float's entry steps the sub-counter
  // (caption.sty:660 `\let\captionlistentry\caption@sublistentry`), which `\@captype` is here.
  // Run 340: 207 first errors (witnesses 2604.10403, 2103.15767, 2103.01737).
  DefMacro!("\\captionlistentry OptionalMatch:* []{}", sub[(star, captype, _entry)] {
    if star.is_some() {
      return Ok(Tokens!());
    }
    if let Some(captype) = captype {
      let mut tokens = vec![T_CS!("\\refstepcounter"), T_BEGIN!()];
      tokens.extend(captype.unlist());
      tokens.push(T_END!());
      return Ok(Tokens::new(tokens));
    }
    Ok(if !has_meaning(&T_CS!("\\@captype")) {
      Error!("unexpected", "\\captionlistentry", "\\captionlistentry outside float");
      Tokens!()
    } else if lookup_bool("lx@in@float") {
      Tokens!(
        T_CS!("\\lx@donecaptiontrue"),
        T_CS!("\\@@add@caption@counters"),
        T_CS!("\\lx@phantom@subcaption")
      )
    } else {
      Tokens!(T_CS!("\\refstepcounter"), T_BEGIN!(), T_CS!("\\@captype"), T_END!())
    })
  });
  // caption.sty:415-428 `\captiontext*[<number>]{<text>}`: the float's caption typeset without a counter
  // step or a list entry — unstarred the caption (`\caption@@make`), starred the same unboxed
  // (caption3.sty:1661 `\caption@@@make`): the label, the separator and the text, as papers set a panel's "(a)" over its graphic with
  // `\captiontext*{}` after a `\phantomcaption`. `[<number>]` is the counter's value for it, in a group
  // (`\caption@@@text`). The label is the type's `\lx@fnum@@`, as a caption's; a sub-float's
  // (`\@captype` a sub-type in subcaption's groups and sub-floats: caption.sty:661
  // `\let\captiontext\caption@subtext`) is its "(a)". Outside a float, caption's `\caption@OutsideFloat`
  // error, the arguments dropped. Run 340: 10 first errors (witnesses 2407.10358, 2409.07679, 2309.05387).
  DefMacro!("\\captiontext OptionalMatch:* []{}", sub[(_star, number, text)] {
    if !has_meaning(&T_CS!("\\@captype")) {
      Error!("unexpected", "\\captiontext", "\\captiontext outside float");
      return Ok(Tokens!());
    }
    let captype = do_expand(T_CS!("\\@captype"))?.to_string();
    let captype = captype.trim();
    let mut tokens = vec![T_CS!("\\begingroup")];
    if let Some(number) = number {
      tokens.push(T_CS!(&s!("\\c@{captype}")));
      tokens.push(T_OTHER!("="));
      tokens.extend(number.unlist());
      tokens.push(T_CS!("\\relax"));
    }
    tokens.extend([T_CS!("\\lx@fnum@@"), T_BEGIN!()]);
    tokens.extend(Explode!(captype));
    tokens.push(T_END!());
    // With text, the label's separator before it, the ": " of a kernel caption (`\format@title@<type>`, sect09.rs),
    // here as text: what `\captiontext` sets is text in the float, not its `ltx:caption`. Without text, the label
    // alone (caption3's empty-text form, the "(a)" over a panel).
    if !text.is_empty() {
      tokens.extend(ExplodeText!(": "));
      tokens.extend(text.unlist());
    }
    tokens.push(T_CS!("\\endgroup"));
    Ok(Tokens::new(tokens))
  });

  // caption3.sty:1468-1483, :1661-1715: caption formats a float's caption itself — the label is the label format
  // applied to the type's name and number (`\caption@fnum`), the separator the label separator's, the fonts and the
  // text format caption's options — where the kernel's `\@makecaption` sets "Figure 1: text". The kernel's caption
  // hook (`\lx@format@caption@@`, sect09.rs) takes the settings `\captionsetup` and the package options store
  // (`caption_format_tokens`). Perl's binding stores them and reads none (caption.sty.ltxml:62-68; KNOWN_PERL_ERRORS
  // #795), so `labelsep=period`, `name=Fig.`, `labelformat=parens`, `labelfont=bf` made no difference.
  DefMacro!("\\lx@format@caption@@{}{}", sub[(ty, text)] { caption_format_tokens(ty, text) });
  DefMacro!("\\lx@format@scaption@@{}{}", sub[(ty, text)] { caption_star_format_tokens(ty, text) });
  // caption3.sty:991-993: `skip=`/`aboveskip=` is `\abovecaptionskip`, `belowskip=` is `\belowcaptionskip`.
  DefMacro!("\\lx@caption@options", sub[_args] {
    let ty = do_expand(T_CS!("\\@captype"))?.to_string().trim().to_string();
    let get = |key: &str| caption_skip_setting(&ty, key);
    let mut tokens = Vec::new();
    for (register, value) in [
      ("\\abovecaptionskip", get("skip").or_else(|| get("aboveskip"))),
      ("\\belowcaptionskip", get("belowskip")),
    ] {
      if let Some(value) = value {
        let assignment = TeXString::assembled(s!("\\setlength{register}{{{value}}}"));
        tokens.extend(tokenize(assignment).unlist());
      }
    }
    Ok(Tokens::new(tokens))
  });
  // `\lx@caption@skip{above|below}{<position>}<glue>`: caption3.sty:987-993's `\abovecaptionskip` (`skip=`,
  // `aboveskip=`) or `\belowcaptionskip` (`belowskip=`, 0pt unless set: a zero one adds nothing) as a margin of the
  // `ltx:caption`, on the side caption.sty:251-258 puts it. Issue #787.
  DefConstructor!("\\lx@caption@skip{}{} Glue", sub[document, args] {
    let register = args[0].as_ref().map(ToString::to_string).unwrap_or_default();
    let position = args[1].as_ref().map(ToString::to_string).unwrap_or_default();
    let length: Dimension = match args[2].as_ref().map(|g| g.data()) {
      Some(DigestedData::RegisterValue(v)) => v.into(),
      _ => return Ok(()),
    };
    let Some(mut caption) = document.get_element() else { return Ok(()) };
    if document::get_node_qname(&caption) != pin!("ltx:caption") || (register == "below" && length.value_of() == 0) {
      return Ok(());
    }
    let top = match position.trim() {
      "top" | "t" | "above" => true,
      "bottom" | "b" | "below" => false,
      // `auto` in vertical mode: top while the list holds no box (caption3.sty:1034-1045 `\prevdepth`; ltcaption's
      // `\LT@rows`), past `\captionof`'s wrapper (`auto@outer`) to the list it stands in.
      auto => {
        let preceded = |node: &Node| {
          std::iter::successors(node.get_prev_sibling(), Node::get_prev_sibling).any(|n| {
            n.get_type() == Some(NodeType::ElementNode)
              && !matches!(with(document::get_node_qname(&n), |q| q.to_string()).as_str(),
                "ltx:tags" | "ltx:toccaption")
          })
        };
        !(preceded(&caption)
          || (auto == "auto@outer" && caption.get_parent().is_some_and(|wrapper| preceded(&wrapper))))
      },
    };
    let side = if (register == "above") == top { "bottom" } else { "top" };
    add_caption_style(document, &mut caption, &s!("margin-{side}:{}", length.to_attribute()))?;
  }, sizer => 0, reversion => "");
  // `\lx@caption@justify{<text-align>}{<singlelinecheck>}`: a set justification replaces the alignment class a
  // `\centering` &c. of the caption's float gives it (`_justified`, the float's `after_close` below): TeX's caption box
  // runs `\@parboxrestore`. Under `singlelinecheck` a caption that fits one line is centred (caption3.sty:1497, :1568
  // `\caption@slc`): a fit-content box between auto margins.
  DefConstructor!("\\lx@caption@justify{}{}", sub[document, args] {
    let align = args[0].as_ref().map(ToString::to_string).unwrap_or_default();
    let single_line = args[1].as_ref().is_some_and(|a| !a.to_string().is_empty());
    let Some(mut caption) = document.get_element() else { return Ok(()) };
    if document::get_node_qname(&caption) != pin!("ltx:caption") {
      return Ok(());
    }
    document.remove_class(&mut caption, CAPTION_ALIGN_CLASSES);
    document.set_attribute(&mut caption, "_justified", "true")?;
    let fit = if single_line { ";width:fit-content;margin-left:auto;margin-right:auto" } else { "" };
    add_caption_style(document, &mut caption, &s!("text-align:{align}{fit}"))?;
  }, sizer => 0, reversion => "");
  for float in ["ltx:figure", "ltx:table", "ltx:float"] {
    Tag!(float, after_close => sub[document, node, _whatsit] {
      for mut caption in document.findnodes(".//ltx:caption[@_justified]", Some(node)) {
        document.remove_class(&mut caption, CAPTION_ALIGN_CLASSES);
      }
    });
  }
  // `\caption@autoposition`'s mode test, when the caption begins (caption3.sty:1034-1045): horizontal mode is
  // `bottom`; in vertical mode `\lx@caption@skip` reads the list, past `\captionof`'s wrapper outside a float.
  DefPrimitive!("\\lx@caption@where{}", sub[args] {
    let of: Tokens = args.into_iter().next().unwrap().into();
    let of = !of.is_empty();
    let auto = if mode_ends_with("horizontal") {
      "bottom"
    } else if of && !lookup_bool("lx@in@float") {
      "auto@outer"
    } else {
      "auto"
    };
    assign_value("lx@caption@auto", Stored::String(pin(auto)), Some(Scope::Global));
  });
  // caption3.sty:1021-1026 `\caption@iftop`, `\caption@fixposition`: which side of its float the caption is on, fixed in
  // the group where it is first asked: `position=`, else as `\caption@autoposition` finds the first caption (on top
  // where nothing is set above it), and `bottom` before one. caption3 alone (subfig's `caption=false`) never looks.
  DefMacro!("\\lx@caption@iftop", sub[_args] {
    fix_caption_position(false)?;
    Ok(Tokens!(T_CS!(if lookup_string(CAPTION_SIDE) == "top" { "\\@firstoftwo" } else { "\\@secondoftwo" })))
  });
  DefPrimitive!("\\lx@caption@fixposition", { fix_caption_position(!has_meaning(&T_CS!("\\lx@caption@kernel@only")))?; });

  // caption3.sty:1468-1472 `\caption@fnum`: the label format's name argument is `\@nameuse{<type>name}`, empty when
  // the type has none; for a float.sty type without one, its `\floatname` (caption.sty:878-881
  // `\caption@float@setname`: `\<type>name` is `\fname@<type>` when it is undefined or `\relax`, `\expandafter\ifx
  // \csname #1name\endcsname\relax`), so minted's float.sty `listing` under LIPIcs's boxed
  // label format reads "Listing 4" (2602.12973; guard `perfect_kernel_batch78s::caption_label_format_names_a_float_sty_type`).
  // The title takes the caption's text as caption3 does, `\long` (`\newcommand\caption@@make[2]`, caption3.sty:1488): a
  // caption with a paragraph break (1907.05060's elife figures) erred "Paragraph ended before \format@title@figure".
  // Guard `perfect_kernel_batch73a::caption_package_title_takes_a_paragraph_break`.
  RawTeX!(r"\def\lx@caption@fnum#1#2{\expandafter\def\csname fnum@#2\endcsname{\csname caption@labelformat@#1\endcsname{\expandafter\ifx\csname #2name\endcsname\relax\ifcsname fname@#2\endcsname\csname fname@#2\endcsname\fi\else\csname #2name\endcsname\fi}{\lx@the@@{#2}}}}
\def\lx@caption@settitle#1#2{\expandafter\long\expandafter\def\csname format@title@#1\endcsname##1{\lx@tag[][#2]{\lx@fnum@@{#1}}##1}}
\def\lx@caption@addfont#1#2{\@ifundefined{#1}{\@namedef{#1}{}}{}\expandafter\l@addto@macro\csname #1\endcsname{#2}}");

  // caption3.sty:1757-1773 `\ForEachCaptionType`: its code runs for each float type newfloat knows, those it declares
  // later included (`\newfloat@hook`, newfloat.sty:302, :310-320); before newfloat, for the kernel's two.
  RawTeX!(r"\newcommand*\ForEachCaptionType{\@ifstar{\caption@foreach@type\@gobble}{\caption@foreach@type\@iden}}
\newcommand\caption@foreach@type[2]{%
  \ifdefined\ForEachFloatingEnvironment\ForEachFloatingEnvironment*{#2}\else
    \def\@elt##1{#2}\ifdefined\c@figure\@elt{figure}\fi\ifdefined\c@table\@elt{table}\fi\let\@elt\relax\fi
  #1{\newfloat@addtohook{#2}}}
\providecommand\newfloat@addtohook[1]{\toks@=\expandafter{\newfloat@hook{##1}#1}%
  \edef\@tempa{\def\noexpand\newfloat@hook####1{\the\toks@}}\@tempa}
\providecommand*\newfloat@hook[1]{}");

  // caption3.sty:1774-1806 `\DeclareCaptionSubType*[<numbering>]{<type>}`: the sub-type `sub<type>`, its counter
  // reset by the type's (`\newcounter{sub<type>}[<type>]`) unless a package made it — caption's error, the
  // numbering still set — its number `\<numbering>{sub<type>}` referenced after the type's (`\p@sub<type>`) or, starred,
  // printed after it with a dot (`\thefigure.\alph{subfigure}`). caption3's empty `\sub<type>name` (:1791) is left
  // out, as subcaption_sty.rs does (a defined name makes the `typerefnum` tag). The TOC entry (`\l@sub<type>`, :1795) is
  // the list's, built here from the floats. Was a no-op in subcaption_sty.rs and undefined with caption alone (39
  // papers' first error in run 336: 1202.5818, 1604.05412, 2002.03129, 2106.01798, 1706.00437, 2405.16148, 1907.05468,
  // 2512.12259); Perl has no binding for it either (KNOWN_PERL_ERRORS #795). `\ForEachCaptionSubType`
  // (caption3.sty:1856-1867) runs its code for each sub-type, those declared later included.
  RawTeX!(r"\newcommand*\caption@subtypelist{}
\def\caption@ifin@list#1#2{\ifdefined#1\edef\lx@caption@tempa{\noexpand\in@{,#2,}{,#1,}}\lx@caption@tempa\else\in@false\fi\ifin@\expandafter\@firstoftwo\else\expandafter\@secondoftwo\fi}
\def\caption@ifdefined@subtype{\caption@ifin@list\caption@subtypelist}
\def\lx@caption@addsubtype#1{\caption@ifdefined@subtype{#1}{}{\edef\caption@subtypelist{\ifx\caption@subtypelist\@empty\else\caption@subtypelist,\fi#1}}}
\newcommand\ForEachCaptionSubType{\@ifstar{\caption@foreach@subtype\@gobble}{\caption@foreach@subtype\@iden}}
\newcommand\caption@foreach@subtype[2]{%
  \def\caption@tempb##1{#2}%
  \@for\caption@tempa:=\caption@subtypelist\do{\expandafter\caption@tempb\expandafter{\caption@tempa}}%
  #1{\caption@addto@subtype@hook{#2}}}
\providecommand\caption@addto@subtype@hook[1]{%
  \toks@=\expandafter{\caption@subtype@hook{##1}#1}%
  \edef\@tempa{\def\noexpand\caption@subtype@hook####1{\the\toks@}}%
  \@tempa}
\providecommand*\caption@subtype@hook[1]{}
\newcommand*\DeclareCaptionSubType{\@ifstar{\caption@declaresubtype\@firstoftwo}{\caption@declaresubtype\@secondoftwo}}
\newcommand*\caption@declaresubtype[1]{\@testopt{\caption@@declaresubtype#1}{alph}}
\def\caption@@declaresubtype#1[#2]#3{\@ifundefined{c@#3}{\caption@Error{No float type '#3' defined}}{\caption@@@declaresubtype{#1}{#2}{#3}{sub#3}}}
\newcommand*\caption@@@declaresubtype[4]{%
  \caption@ifdefined@subtype{#4}{}{%
    \@ifundefined{c@#4}%
      {\lx@caption@newsubcounter{#4}{#3}%
       \@namedef{#4autorefname}{\csname #3autorefname\endcsname}%
       \@namedef{ext@#4}{\csname ext@#3\endcsname}%
       \lx@caption@addsubtype{#4}\caption@subtype@hook{#4}}%
      {\caption@subtypesource{#4}\caption@Error{The counter `#4' was already defined by\MessageBreak\caption@subtype@source}}}%
  #1{\@namedef{p@#4}{}\@namedef{the#4}{\csname the#3\endcsname.\@nameuse{#2}{#4}}}%
    {\@namedef{p@#4}{\csname the#3\endcsname}\@namedef{the#4}{\@nameuse{#2}{#4}}}%
  \@namedef{theH#4}{\csname theH#3\endcsname.\arabic{#4}}}
\def\caption@subtypesource#1{\def\caption@subtype@source{an unknown document class or package}%
  \caption@ifin@list\sf@counterlist{#1}{\def\caption@subtype@source{\noexpand\newsubfloat (offered by the subfig package)}}{}}
\@onlypreamble\DeclareCaptionSubType");

  // caption3.sty:1788 `\newcounter{sub<type>}[<type>]`, its ids within the type's as subcaption's (`sf` for a
  // sub-figure, subcaption_sty.rs): `s` and the type's initial.
  DefPrimitive!("\\lx@caption@newsubcounter{}{}", sub[(sub_type, parent)] {
    let (sub_type, parent) = (sub_type.to_string(), parent.to_string());
    let idprefix = s!("s{}", parent.trim().chars().next().map(|c| c.to_ascii_lowercase()).unwrap_or('s'));
    NewCounter!(sub_type.trim(), parent.trim(), idprefix => &idprefix, idwithin => parent.trim());
  });

  // caption.sty:171-172: the package options are `\captionsetup` keys (`\caption@ProcessOptions*{caption}`), with the
  // caption v1 options (:114-147, valid only here): a font shape or series for the label (`bf` is
  // `labelfont+=bf`), a size for the caption (`small`), the rest layout. Ignored before, so
  // `\usepackage[labelsep=period]{caption}` kept "Figure 1:".
  RawTeX!(r"\def\lx@caption@optionsetup#1{\captionsetup{#1}}");
  // A repeat `\usepackage[<options>]{caption}` runs its options as keys (caption3.sty:416-429 patches
  // `\@onefilewithoptions` into `\caption@ExecuteOptions{caption}{<options>}`): subcaption's binding loads caption
  // first, so a document's `\usepackage[font=small]{caption}` after `\usepackage{subcaption}` is that repeat (binding/
  // content.rs `apply_repeat_options`; witness 1602.00134's `[font=footnotesize,labelfont=bf]`, 80 % and bold labels;
  // 50 of 1,057 subcaption papers). The v1 options are first-load-only keys there, caption's "undefined" Error on a
  // repeat. Guard `perfect_kernel_batch78c::caption_options_after_subcaption_apply`.
  // After caption's kernel alone (`\lx@caption@kernel@only`: floatrow.sty:39, subfig's `caption=false`) the load is
  // caption's first in TeX: its options are package options, the v1 ones valid, and caption's `\@makecaption` replaces
  // the class's from then on, so the mark goes, as in subfig_sty.rs (2509.03211, 2409.17596, 2304.03621: `[bf,small]`
  // after floatrow or `[caption=false]{subfig}`, two unknown-key Warnings and the options dropped). Guard
  // `perfect_kernel_batch78c::caption_v1_options_after_caption3_apply`.
  // So too without options (content.rs `_first_load_due`): IEEEtran's "Fig. 1. Main" is caption's "Fig. 1: Main" after
  // `[caption=false]{subfig}`, then `{caption}` (2102.05067, after floatrow). A request for caption3 is no load of caption.
  AssignValue!("caption.sty_keyval_setter" => "\\lx@caption@repeat@options", Scope::Global);
  AssignValue!("caption.sty_first_load_due" => "\\lx@caption@kernel@only", Scope::Global);
  DefMacro!("\\lx@caption@repeat@options{}", sub[(options)] {
    let is_first_load = has_meaning(&T_CS!("\\lx@caption@kernel@only"))
      && lookup_string("fallback_request") != "caption3";
    let mut call = vec![
      T_CS!(if is_first_load { "\\lx@caption@first@load" } else { "\\captionsetup" }),
      T_BEGIN!(),
    ];
    call.extend(options.unlist());
    call.push(T_END!());
    Ok(Tokens::new(call))
  });
  // (caption3.sty:396 leaves `\CurrentOption` empty)
  RawTeX!(r"\def\lx@caption@first@load#1{\@for\CurrentOption:=#1\do{\lx@caption@option}\let\CurrentOption\@empty
    \lx@caption@full@load}");
  DefPrimitive!("\\lx@caption@option", sub[_args] { caption_option() });
  DeclareOption!(None, { caption_option()?; });
  ProcessKeyOptions!();
  // caption.sty:904-908: without the `ruled` option (`caption_option`) a ruled float.sty float takes the caption style
  // `ruled`, `labelfont=bf,labelsep=space,strut=0`, so "Algorithm 1 Two." under a global `labelformat=allcaps`
  // (2106.08363, 2109.00138); with it, the settings as they are.
  if !lookup_bool("lx@caption@ruled@option") {
    declare_caption_style("ruled", &[
      ("labelfont".to_string(), "bf".to_string()),
      ("labelsep".to_string(), "space".to_string()),
      ("strut".to_string(), "0".to_string()),
    ]);
  }
});

/// Record caption style `name` ([`float_style_setting`]) with its settings, `labelseparator` read as `labelsep`
/// (caption3.sty:774-775); a redeclaration replaces it whole.
fn declare_caption_style(name: &str, pairs: &[(String, String)]) {
  let previous = lookup_string(&s!("CAPTION_STYLE_{name}"));
  for key in previous.split(',').filter(|k| !k.is_empty()) {
    assign_value(
      &s!("CAPTION_STYLE_{name}_{key}"),
      Stored::String(pin(String::new())),
      Some(Scope::Global),
    );
  }
  let mut keys = Vec::new();
  for (key, value) in pairs {
    let key = if key == "labelseparator" {
      "labelsep"
    } else {
      key.as_str()
    };
    assign_value(
      &s!("CAPTION_STYLE_{name}_{key}"),
      Stored::String(pin(value.clone())),
      Some(Scope::Global),
    );
    keys.push(key.to_string());
  }
  // (the style's keys, which also says it is declared: never empty, a style of no keys being `,`)
  assign_value(
    &s!("CAPTION_STYLE_{name}"),
    Stored::String(pin(s!(",{}", keys.join(",")))),
    Some(Scope::Global),
  );
}

/// One option of caption's first load (caption.sty:114-147, 171-172): a v1 option sets its key, any other is a key.
fn caption_option() -> Result<()> {
  let option = current_option_text()?;
  let option = option.trim();
  let setup = match option {
    "up" | "it" | "sl" | "sc" | "md" | "bf" | "rm" | "sf" | "tt" => s!("labelfont+={option}"),
    // caption.sty:124-129: a size option is the whole caption font (`\def\captionfont{\small}`), replacing `font=`.
    "scriptsize" | "footnotesize" | "small" | "normalsize" | "large" | "Large" => {
      s!("font={option}")
    },
    // caption.sty:141 `ruled`: no caption style `ruled` is declared (:904-908, after this binding's options).
    "ruled" => {
      assign_value(
        "lx@caption@ruled@option",
        Stored::Bool(true),
        Some(Scope::Global),
      );
      String::new()
    },
    "normal" | "isu" | "hang" | "center" | "centerlast" | "nooneline" | "flushleft"
    | "flushright" | "oneline" | "ignoreLTcapwidth" => String::new(),
    // The option's own tokens, unexpanded, as `\caption@ProcessOptions*` passes them on (caption.sty:171-172):
    // `figurename=\textsc{Fig}` is the name, not `\textsc`'s expansion.
    _ => {
      Digest!(r"\expandafter\lx@caption@optionsetup\expandafter{\CurrentOption}")?;
      String::new()
    },
  };
  if !setup.is_empty() {
    Digest!(tokenize(TeXString::assembled(s!(
      r"\captionsetup{{{setup}}}"
    ))))?;
  }
  Ok(())
}

/// `\CurrentOption`'s text, unexpanded: the option list was read once — `\@pass@ptions` builds `\opt@caption.sty` by a
/// `\protected@xdef` (latex.ltx:18514), which caption.sty:172 `\caption@ProcessOptions*` reads through caption3.sty:398
/// `\@ptionlist` (our engine's path is `\ProcessOptions`' `\protected@edef`, latex.ltx:18557) — and caption hands it to
/// its keys by `\@expandtwoargs` (caption3.sty:374-399), another `\protected@edef` (latex.ltx:1381-1382) that leaves it
/// as it is — so the v1-keyword match reads the macro's body. Expanding it ran a robust command's body
/// at package load (`\DeclareRobustCommand\rb{\laterdefined}` + `[figurename=\rb]{caption}`: an undefined-command
/// Error pdflatex does not give). Guard: `perfect_kernel_batch68h::caption_option_key_is_read_unexpanded`.
pub fn current_option_text() -> Result<String> {
  Ok(match lookup_definition(&T_CS!("\\CurrentOption"))? {
    Some(defn) => match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => body.to_string(),
      _ => String::new(),
    },
    None => String::new(),
  })
}

/// A `\captionsetup` value as text: one pair of enclosing braces is keyval's grouping (`font={small,bf}`).
fn caption_value(value: &str) -> String {
  let value = value.trim();
  match value.strip_prefix('{').and_then(|v| v.strip_suffix('}')) {
    Some(inner)
      if inner.chars().filter(|c| *c == '{').count()
        == inner.chars().filter(|c| *c == '}').count() =>
    {
      inner.trim().to_string()
    },
    _ => value.to_string(),
  }
}

/// `\@captype`'s text, where a float has set it.
fn caption_current_type() -> Result<Option<String>> {
  if !has_meaning(&T_CS!("\\@captype")) {
    return Ok(None);
  }
  let captype = do_expand(T_CS!("\\@captype"))?.to_string();
  Ok(Some(captype.trim().to_string()).filter(|captype| !captype.is_empty()))
}

/// Why `\setcaptionsubtype` does not enter `subtype` (caption.sty:353-360 `\caption@checksubtype`): caption or
/// subcaption has not declared it, its counter subfig's (`\newsubfloat`) or nobody's (a float.sty `\newfloat` type's).
/// With subcaption loaded the sub-types are its own whoever made the counter (2605.20200).
pub(crate) fn refused_subtype(subtype: &str) -> Result<Option<String>> {
  let declared = do_expand(T_CS!("\\caption@subtypelist"))?.to_string();
  Ok(if !has_meaning(&T_CS!(s!("\\c@{subtype}"))) {
    Some(s!("Undefined counter `{subtype}'"))
  } else if package_loaded("subcaption") || declared.split(',').any(|name| name.trim() == subtype) {
    None
  } else {
    Some(s!("The counter `{subtype}' was defined by another package"))
  })
}

/// A caption setting for float type `ty`: the type's own (`\captionsetup[figure]{…}`), else the enclosing type's
/// (`lx@caption@outer`, a `\captionof` of another type: caption applies a float's options when it begins and a
/// `\captionof`'s on top, caption.sty:300-320 `\caption@@settype` → `\caption@setoptions`, so a `\captionof{subtable}`
/// in a table under `\captionsetup[table]{labelsep=space}` is "(a) For participant 1", 2502.11752), else the general one.
///
/// A float.sty float's style comes between them (caption.sty:856-868 `\@float@setevery`, run as the float begins, before
/// the type's options): `\caption@setstyle*\float@style` resets the settings to the caption style of that name when
/// there is one ([`float_style_setting`]: `ruled`), then `\caption@setoptions\float@style` applies the style's typed
/// options (`\captionsetup[ruled]{…}`). So a ruled algorithm.sty float under a global `labelformat=allcaps` prints
/// "Algorithm 1 Two." (2106.08363, wiley-article; a global label format `boxed`, 2109.00138), while LIPIcs's typed
/// `\captionsetup[algorithm]{…}` still applies (review rev78s2 probes wy, mc).
fn caption_setting(ty: &str, key: &str) -> Option<String> {
  let outer = lookup_string("lx@caption@outer");
  let outer = (!outer.is_empty() && outer != ty).then(|| s!("CAPTION_{outer}_{key}"));
  let style = float_style(ty);
  let style_options = (!style.is_empty()).then(|| s!("CAPTION_{style}_{key}"));
  // ltcaption.sty's `\caption@LT@setup`: a longtable's caption takes `\captionsetup[longtable]` over its type's.
  let longtable = lookup_bool("lx@caption@longtable").then(|| s!("CAPTION_longtable_{key}"));
  let found = [
    longtable,
    Some(s!("CAPTION_{ty}_{key}")),
    outer,
    style_options,
  ]
  .iter()
  .flatten()
  .map(|k| lookup_string(k))
  .find(|v| !v.is_empty());
  if found.is_some() {
    return found;
  }
  if let Some(reset) = float_style_setting(&style, key) {
    return reset;
  }
  Some(lookup_string(&s!("CAPTION_{key}"))).filter(|v| !v.is_empty())
}

/// [`caption_setting`] of a caption's skips; for a sub-caption the `[sub]` options too, over subcaption's own 6pt
/// (subcaption.sty:218-222).
fn caption_skip_setting(ty: &str, key: &str) -> Option<String> {
  if !ty.starts_with("sub") {
    return caption_setting(ty, key);
  }
  [s!("CAPTION_{ty}_{key}"), s!("CAPTION_sub_{key}")]
    .iter()
    .map(|name| lookup_string(name))
    .find(|value| !value.is_empty())
    .or_else(|| (key == "skip" && is_defined("\\lx@subcaption@fnum")).then(|| "6pt".to_string()))
}

/// The side of its float the caption is on, once asked (`\lx@caption@iftop`), local to the group.
const CAPTION_SIDE: &str = "lx@caption@side";

/// `\caption@@fixposition` (caption3.sty:1027-1032); `looks`: a caption begins here, which `auto` reads.
fn fix_caption_position(looks: bool) -> Result<()> {
  if !lookup_string(CAPTION_SIDE).is_empty() {
    return Ok(());
  }
  let captype = if has_meaning(&T_CS!("\\@captype")) {
    do_expand(T_CS!("\\@captype"))?.to_string()
  } else {
    String::new()
  };
  // (caption.sty:859: a float.sty float's caption is where its style puts it)
  let top = match float_style(captype.trim()).as_str() {
    "ruled" | "plaintop" => Some("top".to_string()),
    "" => caption_setting(captype.trim(), "position"),
    _ => Some("bottom".to_string()),
  };
  let top = match top.as_deref() {
    Some("top" | "t" | "above") => true,
    Some("bottom" | "b" | "below") => false,
    _ => {
      looks
        && !mode_ends_with("horizontal")
        && !with_own_box_list(|list| list.iter().any(typesets_content))
    },
  };
  assign_value(
    CAPTION_SIDE,
    if top { "top" } else { "bottom" },
    Some(Scope::Local),
  );
  Ok(())
}

/// The `position=auto` side `\lx@caption@where` marked at the caption's `\caption`/`\captionof` (longtable's at its
/// caption), cleared as read: each caption formatted, or dropped, takes its own mark, so none reaches a caption
/// formatted without one (listings' `\lx@format@caption@@{lstlisting}` after a sub-caption: review revCAP2 q5).
fn take_caption_auto() -> String {
  let auto = lookup_string("lx@caption@auto");
  assign_value("lx@caption@auto", Stored::None, Some(Scope::Global));
  auto
}

/// The alignment classes `\centering`, `\raggedright`, `\raggedleft` give a node (sect06.rs `\@add@centering` &c.).
const CAPTION_ALIGN_CLASSES: &str = "ltx_centering ltx_align_left ltx_align_right ltx_align_center";

/// Appends `style` to the caption's `cssstyle`.
fn add_caption_style(document: &mut Document, caption: &mut Node, style: &str) -> Result<()> {
  let style = match caption.get_attribute("cssstyle").filter(|s| !s.is_empty()) {
    Some(previous) => s!("{previous};{style}"),
    None => style.to_string(),
  };
  document.set_attribute(caption, "cssstyle", &style)
}

/// The caption's layout settings for float type `ty` as tokens on its `ltx:caption`: `justification=` as the
/// `text-align` its body's last `\centering`/`\raggedright`/`\raggedleft` (or ragged2e's) sets, `justify` for an empty
/// one (`\caption@hj@<name>`, caption3.sty:955-969, 1361-1364; `\lx@caption@justify`), and the skips
/// (`\lx@caption@skip`); `auto` is the position `\lx@caption@where` marked for this caption ([`take_caption_auto`]).
/// Beyond Perl, which ignores both (caption.sty.ltxml:30,52; OXIDIZED_DESIGN_DIVERGENCES #1024).
fn caption_layout_tokens(ty: &str, auto: String) -> Vec<Token> {
  let get = |key: &str| caption_setting(ty, key);
  let braced = |tokens: &mut Vec<Token>, arg: &str| {
    tokens.push(T_BEGIN!());
    tokens.extend(ExplodeText!(arg));
    tokens.push(T_END!());
  };
  let mut tokens = Vec::new();
  let justification = get("justification").and_then(|name| {
    let defn = lookup_definition(&T_CS!(s!("\\caption@hj@{name}")))
      .ok()
      .flatten()?;
    // `justified`'s empty body has no expansion.
    let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
      return defn.get_expansion().is_none().then_some("justify");
    };
    if body.unlist_ref().is_empty() {
      return Some("justify");
    }
    // A body with no alignment command (`{\hyphenpenalty=10000}`) leaves `\@parboxrestore`'s justified text.
    let last_align = body.unlist_ref().iter().rev().find_map(|t| {
      t.with_cs_name(|cs| match cs {
        "\\centering" | "\\Centering" | "\\centerlast" | "\\centerfirst" => Some("center"),
        "\\raggedright" | "\\RaggedRight" | "\\flushleft" => Some("left"),
        "\\raggedleft" | "\\RaggedLeft" | "\\flushright" => Some("right"),
        "\\justifying" => Some("justify"),
        _ => None,
      })
    });
    last_align.or(Some("justify"))
  });
  if let Some(align) = justification {
    tokens.push(T_CS!("\\lx@caption@justify"));
    braced(&mut tokens, align);
    // caption3.sty:131-139, :677: `singlelinecheck` is on unless set to `0`/`false`/`no`/`off`.
    let single_line = !matches!(
      get("singlelinecheck").as_deref(),
      Some("0" | "false" | "no" | "off")
    );
    braced(&mut tokens, if single_line { "1" } else { "" });
  }
  // `position=auto` as `\caption@autoposition` read it when the caption began (`\lx@caption@where`).
  let mut position = get("position").unwrap_or_default();
  if matches!(position.as_str(), "" | "auto") && !auto.is_empty() {
    position = auto;
  }
  for (register, value) in [
    ("above", get("skip").or_else(|| get("aboveskip"))),
    ("below", get("belowskip")),
  ] {
    if let Some(value) = value {
      tokens.push(T_CS!("\\lx@caption@skip"));
      braced(&mut tokens, register);
      braced(&mut tokens, &position);
      tokens.extend(tokenize(TeXString::assembled(value)).unlist());
      tokens.push(T_CS!("\\relax"));
    }
  }
  tokens
}

/// The float style of a float.sty type whose captions are float.sty's (`float_sty.rs` `record_float_style`, `\newfloat`
/// and `\restylefloat`), as caption.sty:887-893 `\float@getstyle` reads it: `\fst@<type>`'s `\fs@<style>` less its
/// `fs@` (`ruled@notop` after LIPIcs's `\renewcommand\fst@algorithm{\fs@ruled@notop}`, a style caption declares
/// nothing for, so its settings stand: 2008.11837); empty for any other type.
fn float_style(ty: &str) -> String {
  if !lookup_bool(&s!("float@style@{ty}")) {
    return String::new();
  }
  let Ok(Some(defn)) = lookup_definition(&T_CS!(s!("\\fst@{ty}"))) else {
    return String::new();
  };
  match defn.get_expansion() {
    Some(ExpansionBody::Tokens(body)) => match body.unlist_ref().as_slice() {
      [cs] if cs.get_catcode() == Catcode::CS => cs
        .with_cs_name(|name| name.strip_prefix("\\fs@").map(str::to_string))
        .unwrap_or_default(),
      _ => String::new(),
    },
    _ => String::new(),
  }
}

/// A caption setting a float.sty float's style gives: `None` when the float style names no caption style
/// ([`declare_caption_style`]: caption.sty's `ruled`, a document's `\DeclareCaptionStyle{ruled}{…}`; `plain`,
/// `plaintop` and `boxed` have none) or leaves the key alone, else the style's value or, for a key it does not set, the
/// value caption3.sty:655-662 `\caption@resetstyle` resets it to (`Some(None)`: nothing, the class's).
fn float_style_setting(style: &str, key: &str) -> Option<Option<String>> {
  if style.is_empty() || lookup_string(&s!("CAPTION_STYLE_{style}")).is_empty() {
    return None;
  }
  let declared = lookup_string(&s!("CAPTION_STYLE_{style}_{key}"));
  if !declared.is_empty() {
    return Some(Some(declared));
  }
  match key {
    "labelformat" => Some(Some("default".to_string())),
    "labelsep" => Some(Some("colon".to_string())),
    "format" | "textformat" | "font" | "labelfont" | "textfont" | "size" | "justification" => {
      Some(None)
    },
    _ => None,
  }
}

/// caption3.sty:852-858: a font option's value is a list of caption fonts (`font={small,it}`, `labelfont=bf`,
/// `font={color=blue}`), each `\caption@font@<name>{<value>}`; an undeclared one is caption's error.
fn caption_font_tokens(spec: &str) -> Result<Vec<Token>> {
  let mut tokens = Vec::new();
  let mut depth = 0i32;
  let mut items = vec![String::new()];
  for c in spec.chars() {
    match c {
      '{' => depth += 1,
      '}' => depth -= 1,
      ',' if depth == 0 => {
        items.push(String::new());
        continue;
      },
      _ => {},
    }
    if let Some(last) = items.last_mut() {
      last.push(c);
    }
  }
  for item in items {
    // keyval strips one pair of braces around an item (`font={{stretch=1},footnotesize}`, 1706.05280).
    let item = caption_value(&item);
    let (name, value) = match item.split_once('=') {
      Some((name, value)) => (name.trim().to_string(), caption_value(value)),
      None => (item.trim().to_string(), String::new()),
    };
    if name.is_empty() {
      continue;
    }
    let font = T_CS!(&s!("\\caption@font@{name}"));
    if is_defined_token(&font) {
      tokens.push(font);
      tokens.push(T_BEGIN!());
      tokens.extend(tokenize(TeXString::assembled(value)).unlist());
      tokens.push(T_END!());
    } else {
      Error!("undefined", &name, &s!("Undefined font `{name}'"));
    }
  }
  Ok(tokens)
}

/// caption3.sty:792-797 `textformat=empty`: the caption text is dropped, its `\label`s kept.
fn caption_labels_only(text: Tokens) -> Tokens {
  let tokens = text.unlist();
  let mut kept = Vec::new();
  let mut i = 0;
  while i < tokens.len() {
    // (`\lx@caption@postlabel`: the kernel's `\label` after the caption, sect09.rs; `\lx@label@type`: its
    // cleveref type)
    if tokens[i] == T_CS!("\\label")
      || tokens[i] == T_CS!("\\lx@caption@postlabel")
      || tokens[i] == T_CS!("\\lx@label@type")
    {
      kept.push(tokens[i]);
      i += 1;
      let mut depth = 0;
      while i < tokens.len() {
        let token = tokens[i];
        kept.push(token);
        i += 1;
        match token.get_catcode() {
          Catcode::BEGIN => depth += 1,
          Catcode::END => {
            depth -= 1;
            if depth <= 0 {
              break;
            }
          },
          _ if depth == 0 => break,
          _ => {},
        }
      }
    } else {
      i += 1;
    }
  }
  Tokens::new(kept)
}

/// `\lx@caption@outer{<type>}` for the `\@captype` in force where a `\captionof` stands — the enclosing float's, or
/// the type an earlier `\captionof` left outside floats — whose options caption has applied (`caption_setting`).
fn caption_outer_type() -> Result<Vec<Token>> {
  if !has_meaning(&T_CS!("\\@captype")) {
    return Ok(Vec::new());
  }
  let mut tokens = vec![T_CS!("\\lx@caption@outer"), T_BEGIN!()];
  tokens.extend(ExplodeText!(&do_expand(T_CS!("\\@captype"))?.to_string()));
  tokens.push(T_END!());
  Ok(tokens)
}

/// `\begin{name}` + `args` and `\end{name}` for a float the binding itself opens, `written` being the name's tokens.
/// Where `{name}` is ours they are its two control sequences (Perl's "Magic cs!", caption.sty.ltxml:124-127), whatever
/// the document made of `\name` and `\begin`'s group (apa6 `man` + endfloat, 2512.16489).
fn own_environment(name: &str, written: Vec<Token>, args: Vec<Token>) -> (Vec<Token>, Vec<Token>) {
  let (begin, end) = (T_CS!(s!("\\begin{{{name}}}")), T_CS!(s!("\\end{{{name}}}")));
  let (mut open, close) = if is_defined_token(&begin) && is_defined_token(&end) {
    (vec![begin], vec![end])
  } else {
    let named = |cs: &str| {
      let mut tokens = vec![T_CS!(cs), T_BEGIN!()];
      tokens.extend(written.iter().cloned());
      tokens.push(T_END!());
      tokens
    };
    (named("\\begin"), named("\\end"))
  };
  open.extend(args);
  (open, close)
}

/// The environment a binding names to host a `\captionof` of a type that is no environment (`\end<type>` undefined):
/// `captionof_environment@<type>`, set by subfigure_sty.rs (`subfigure` is subfigure.sty's command, its panel the
/// binding's `{@subfigure}`). Witnesses 2508.00020, 2605.30420.
fn captionof_host(ty: &str) -> Result<Option<String>> {
  Ok(if lookup_definition(&T_CS!(s!("\\end{ty}")))?.is_none() {
    lookup_value(&s!("captionof_environment@{ty}")).map(|env| env.to_string())
  } else {
    None
  })
}

/// caption3.sty:1713-1748 `\caption@ifempty`: a caption text is empty when nothing is left once its spaces, a leading
/// `\ignorespaces` and its `\label{…}`, `\index{…}` and `\glossary{…}` are taken away (`\caption{\label{f3}}`,
/// pdflatex "Figure 3" with no separator); a group, even an empty one, is text.
fn caption_text_is_empty(text: &Tokens) -> bool {
  let tokens = text.unlist_ref();
  let mut i = 0;
  let skip_spaces = |i: &mut usize| {
    while tokens
      .get(*i)
      .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
    {
      *i += 1;
    }
  };
  loop {
    skip_spaces(&mut i);
    let Some(token) = tokens.get(i) else {
      return true;
    };
    i += 1;
    if *token == T_CS!("\\ignorespaces") {
      continue;
    }
    if *token == T_CS!("\\label")
      || *token == T_CS!("\\lx@caption@postlabel")
      || *token == T_CS!("\\lx@label@type")
      || *token == T_CS!("\\index")
      || *token == T_CS!("\\glossary")
    {
      // `\@gobbletwo`: the command and its argument, a group or one token.
      skip_spaces(&mut i);
      if tokens
        .get(i)
        .is_some_and(|t| t.get_catcode() == Catcode::BEGIN)
      {
        let mut depth = 0;
        while let Some(t) = tokens.get(i) {
          i += 1;
          match t.get_catcode() {
            Catcode::BEGIN => depth += 1,
            Catcode::END => {
              depth -= 1;
              if depth == 0 {
                break;
              }
            },
            _ => {},
          }
        }
      } else {
        i += 1;
      }
      continue;
    }
    return false;
  }
}

/// A float's caption as caption formats it (caption3.sty:1661-1715), from its settings for the type: the type's name
/// (`name=`), its label format (`labelformat=`, the type's `\fnum@<type>` for `original`/`default`), its label
/// separator (`labelsep=`, none for an empty caption, :1680-1683), its fonts (`font=` for the whole caption,
/// `labelfont=` for the label, `textfont=` for the text) and its text format (`textformat=`). With none set the
/// caption is the class's (`\lx@format@title@@`), whose `\@makecaption` caption has replaced by its own
/// (`\lx@caption@makecaption`) — but a float.sty float's, which float.sty makes itself and caption makes instead
/// (caption.sty:856-868), takes caption's default separator for the class (`CAPTION_DEFAULT_LABELSEP`: acmart's journal
/// formats "Program 1. …", review rev78s2 finding 5), except after caption's kernel alone (`\lx@caption@kernel@only`:
/// floatrow, subfig's `caption=false`), which formats nothing. Sub-captions keep their packages' formats
/// (subcaption_sty.rs, subfig_sty.rs).
fn caption_format_tokens(ty: Tokens, text: Tokens) -> Result<Tokens> {
  let auto = take_caption_auto();
  let ty_name = ty.to_string().trim().to_string();
  let text_empty = caption_text_is_empty(&text);
  // A `\captionof` panel a binding hosts (`\lx@caption@hosted`, `\@captionof@`) is caption's `\caption` of that
  // type, so caption formats it as any other, after caption's kernel alone too: its default separator (caption3.sty:787
  // `\SetCaptionDefault{labelseparator}{colon}`), its `labelformat=` (`empty`: no label, 2605.30420) and its own fonts
  // in place of the sub-float package's (1608.05355, 1806.00503).
  let hosted = lookup_bool("lx@caption@hosted");
  let get = |key: &str| caption_setting(&ty_name, key);
  let format = get("labelformat").filter(|f| f != "default" && f != "original");
  let float_sty_caption =
    lookup_bool(&s!("float@style@{ty_name}")) && !is_defined("\\lx@caption@kernel@only");
  let separator = get("labelsep").filter(|s| s != "default").or_else(|| {
    (hosted || float_sty_caption).then(|| {
      let default = lookup_string(CAPTION_DEFAULT_LABELSEP);
      if default.is_empty() {
        "colon".to_string()
      } else {
        default
      }
    })
  });
  let (font, label_font, text_font) = (get("font"), get("labelfont"), get("textfont"));
  // caption3.sty:1680-1683: an empty text also takes the `simple` text format (`textformat=period` adds no ".").
  let text_format = get("textformat").filter(|f| f != "simple" && f != "default" && !text_empty);
  let name = lookup_tokens(&s!("CAPTION_{ty_name}_name@tokens"));
  let mut line_break: Vec<Token> = Vec::new();
  // No type (a caption whose type an argument scan lost) has nothing to format, nor a type whose package makes its
  // captions itself (`lx@caption@own@<type>`: algorithm2e's `algorithm`, algorithm2e_sty.rs) — unless float.sty made
  // the type, whose captions caption makes (algorithm.sty's `\newfloat{algorithm}` beside `[algo2e]{algorithm2e}`:
  // "Algorithm 1 Leakage Removal", 2204.02306, 1812.03871, 2408.08621).
  let passthrough = ty_name.is_empty()
    || (lookup_bool(&s!("lx@caption@own@{ty_name}")) && !float_sty_caption)
    || (ty_name.starts_with("sub") && !hosted)
    || (format.is_none()
      && separator.is_none()
      && font.is_none()
      && label_font.is_none()
      && text_font.is_none()
      && text_format.is_none()
      && name.is_none()
      && !text_empty);
  let explode = |s: &str| ExplodeText!(s);
  let mut tokens = if ty_name.is_empty() || (ty_name.starts_with("sub") && !hosted) {
    Vec::new()
  } else {
    caption_layout_tokens(&ty_name, auto)
  };
  let braced = |tokens: &mut Vec<Token>, inner: Vec<Token>| {
    tokens.push(T_BEGIN!());
    tokens.extend(inner);
    tokens.push(T_END!());
  };
  if !passthrough {
    tokens.push(T_CS!("\\begingroup"));
    // caption3.sty:1686 `\caption@applyfont`: caption's fonts, not subfigure.sty's `\subcapsize\subcaplabelfont` — nor
    // float.sty's `\@fs@cfont` (`\rmfamily` for the plain styles, float_sty.rs `\fnum@font@<type>`), as caption makes a
    // float.sty caption with its own `\caption@@make` (caption.sty:860-861): acmart sigchi-a's "Program 1" in the sans
    // body, not serif (review rev78y finding 5).
    if hosted || float_sty_caption {
      for font_cs in [s!("fnum@font@{ty_name}"), s!("format@title@font@{ty_name}")] {
        tokens.extend([T_CS!("\\let"), T_CS!(&s!("\\{font_cs}")), T_CS!("\\@empty")]);
      }
    }
    if let Some(name) = name {
      tokens.push(T_CS!("\\lx@caption@setname"));
      braced(&mut tokens, explode(&ty_name));
      braced(&mut tokens, name.unlist());
    }
    let font_tokens = font
      .as_deref()
      .map(caption_font_tokens)
      .transpose()?
      .unwrap_or_default();
    if font.is_some() || label_font.is_some() {
      let mut fonts = font_tokens.clone();
      fonts.extend(
        label_font
          .as_deref()
          .map(caption_font_tokens)
          .transpose()?
          .unwrap_or_default(),
      );
      tokens.push(T_CS!("\\lx@caption@addfont"));
      braced(&mut tokens, explode(&s!("fnum@font@{ty_name}")));
      braced(&mut tokens, fonts);
    }
    if font.is_some() || text_font.is_some() {
      let mut fonts = font_tokens;
      fonts.extend(
        text_font
          .as_deref()
          .map(caption_font_tokens)
          .transpose()?
          .unwrap_or_default(),
      );
      tokens.push(T_CS!("\\lx@caption@addfont"));
      braced(&mut tokens, explode(&s!("format@title@font@{ty_name}")));
      braced(&mut tokens, fonts);
    }
    if let Some(format) = format {
      if is_defined(&s!("\\caption@labelformat@{format}")) {
        tokens.push(T_CS!("\\lx@caption@fnum"));
        braced(&mut tokens, explode(&format));
        braced(&mut tokens, explode(&ty_name));
      } else {
        Error!(
          "undefined",
          &format,
          &s!("Undefined label format `{format}'")
        );
      }
    }
    // caption3.sty:1680-1683: an empty caption text (`caption_text_is_empty`) has no separator. A separator that
    // breaks the line (`\caption@LabelSeparatorWithNewline`, caption3.sty:769, :782: `newline`) is the text's first
    // line break, the tag's `close` being text.
    let separator_cs = if text_empty {
      Some(Vec::new())
    } else if let Some(separator) = separator {
      if is_defined(&s!("\\caption@lsep@{separator}")) {
        let crlist = do_expand(T_CS!("\\caption@labelsep@crlist"))?.to_string();
        if crlist.split(',').any(|item| item.trim() == separator) {
          line_break = vec![T_CS!(&s!("\\caption@lsep@{separator}"))];
          Some(Vec::new())
        } else {
          Some(vec![T_CS!(&s!("\\caption@lsep@{separator}"))])
        }
      } else {
        Error!(
          "undefined",
          &separator,
          &s!("Undefined label separator `{separator}'")
        );
        None
      }
    } else {
      None
    };
    if let Some(separator_cs) = separator_cs {
      tokens.push(T_CS!("\\lx@caption@settitle"));
      braced(&mut tokens, explode(&ty_name));
      braced(&mut tokens, separator_cs);
    }
  }
  let text = caption_text_stand_in(caption_text_format(
    text,
    text_format.filter(|_| !passthrough),
  )?);
  tokens.push(T_CS!("\\lx@format@title@@"));
  braced(&mut tokens, ty.unlist());
  line_break.extend(text.unlist());
  braced(&mut tokens, line_break);
  if !passthrough {
    tokens.push(T_CS!("\\endgroup"));
  }
  Ok(Tokens::new(tokens))
}

/// caption3.sty:1706-1707 `\caption@textformat{#2}\caption@ifstrut`: the text's last macro reads a token, not a `}`
/// (tex.web §395); `\lx@empty` stands in, as for the kernel's caption (sect09.rs). It follows the emptiness test, as an
/// empty text has no separator (:1680-1683), and the text format, whose own tokens come first (`period`'s `.`). The
/// `\unskip` after it is what that token then does: `\caption@ifstrut`'s `\@finalstrut` starts with `\unskip`
/// (latex.ltx:16396), and with `strut=0` `\caption@textend`'s `\par` drops the last glue (tex.web §816), so an
/// `\xspace` at the text's end leaves no space either way.
fn caption_text_stand_in(text: Tokens) -> Tokens {
  let mut tokens = text.unlist();
  tokens.push(T_CS!("\\lx@empty"));
  tokens.push(T_CS!("\\unskip"));
  Tokens::new(tokens)
}

/// A caption's text in its text format (`textformat=`, caption3.sty:1708 `\caption@textformat{#2}`; `empty` keeps
/// only its labels).
fn caption_text_format(text: Tokens, text_format: Option<String>) -> Result<Tokens> {
  Ok(match text_format {
    Some(f) if f == "empty" => caption_labels_only(text),
    Some(f) if is_defined(&s!("\\caption@textformat@{f}")) => {
      let mut wrapped = vec![T_CS!(&s!("\\caption@textformat@{f}")), T_BEGIN!()];
      wrapped.extend(text.unlist());
      wrapped.push(T_END!());
      Tokens::new(wrapped)
    },
    Some(f) => {
      Error!("undefined", &f, &s!("Undefined text format `{f}'"));
      text
    },
    None => text,
  })
}

/// A starred caption as caption formats it: caption.sty:210-227 `\caption@star` makes it through the full
/// `\caption@make` with `\ifcaption@star` true, which leaves out the label and its separator (caption3.sty:1688-1699)
/// and sets the text in the caption's fonts (`font=` then `textfont=`, `\caption@applyfont` and `\captiontextfont`,
/// :1686, :1701) and its text format (`textformat=`, the `simple` one for an empty text, :1680-1683). With none of
/// them set, the text as written (the kernel's `\lx@format@scaption@@`); a sub-caption keeps its package's format, as
/// in [`caption_format_tokens`]. Probe `capstar.tex` (sel78k, `[font=small,labelfont=bf,textfont=it]`: the starred
/// caption italic and small, as pdflatex sets it); guard `perfect_kernel_batch78l::caption_star_takes_the_caption_fonts`.
fn caption_star_format_tokens(ty: Tokens, text: Tokens) -> Result<Tokens> {
  let auto = take_caption_auto();
  let ty_name = ty.to_string().trim().to_string();
  let hosted = lookup_bool("lx@caption@hosted");
  if ty_name.is_empty() || (ty_name.starts_with("sub") && !hosted) {
    return Ok(caption_text_stand_in(text));
  }
  let get = |key: &str| caption_setting(&ty_name, key);
  let (font, text_font) = (get("font"), get("textfont"));
  let text_format =
    get("textformat").filter(|f| f != "simple" && f != "default" && !caption_text_is_empty(&text));
  let mut tokens = caption_layout_tokens(&ty_name, auto);
  if font.is_none() && text_font.is_none() && text_format.is_none() {
    tokens.extend(caption_text_stand_in(text).unlist());
    return Ok(Tokens::new(tokens));
  }
  tokens.push(T_BEGIN!());
  for spec in [font, text_font].iter().flatten() {
    tokens.extend(caption_font_tokens(spec)?);
  }
  tokens.extend(caption_text_stand_in(caption_text_format(text, text_format)?).unlist());
  tokens.push(T_END!());
  Ok(Tokens::new(tokens))
}

/// The float has been continued: its number has its suffixes (`\caption@@@continuedfloat`, which gobbles itself).
const CONTINUED: &str = "lx@caption@continued";

/// caption.sty:504-511, :519-533: a float continues only the type stepped last
/// (`\continuedfloat@captype`, set on every real step), else caption's error; then
/// `continuedfloat` steps, the float's next step keeps its number when `suppress_step`
/// (`\caption@setcontinued`, a global flag the float's next step uses up, :590-599, or the next
/// float's begin clears, :173-192, :300-303;
/// subfig steps the counter back itself), and — once per float — the number and the ids take the
/// suffixes (`\caption@@@continuedfloat`, which gobbles itself).
fn continue_float(captype: &str, suppress_step: bool) -> Result<()> {
  let last = do_expand(T_CS!("\\continuedfloat@captype"))?.to_string();
  if last != captype {
    Error!(
      "unexpected",
      "\\ContinuedFloat",
      s!("Continued `{captype}' after `{last}'")
    );
    return Ok(());
  }
  step_counter("continuedfloat", false)?;
  if suppress_step {
    engine::latex_constructs::set_caption_continued();
  }
  if !lookup_bool(CONTINUED) {
    assign_value(CONTINUED, true, Some(Scope::Local));
    let mut tokens = vec![T_CS!("\\lx@caption@addto@continued"), T_BEGIN!()];
    tokens.extend(Explode!(captype));
    tokens.push(T_END!());
    unread(Tokens::new(tokens));
  }
  Ok(())
}

/// A sub-caption's label (`\fnum@sub<type>`): its label format applied to the sub-float's
/// `number` (caption3.sty:734-737). The format is the first non-empty `\captionsetup` setting among
/// `keys` (state keys, the most specific first: `CAPTION_sub<type>_labelformat`, then the package's
/// family — subcaption's `[sub]`, subfig's `[subfloat]`), else the package's `default` (`parens` for
/// both: subcaption.sty:218-222, subfig.sty:285-288). An undefined format is caption3's
/// `\caption@Error{Undefined label format}`, the label keeping the default.
pub fn sub_label_tokens(keys: &[String], default: &str, number: Tokens) -> Result<Tokens> {
  let format = match keys
    .iter()
    .map(|key| lookup_string(key))
    .find(|value| !value.is_empty())
  {
    Some(format) => format,
    None => v1_option_labelformat(keys)?.unwrap_or_else(|| default.to_string()),
  };
  // (a caption3 before v2.0 a paper ships and a raw floatrow loads names a format `\caption@lfmt@<name>`, v1.8h:619-620;
  // subfig[caption=false] then loads no caption binding: 2010.15148 2011.14129 2102.00283 2112.02137 2201.07802)
  let formatter = |name: &str| {
    [
      s!("\\caption@labelformat@{name}"),
      s!("\\caption@lfmt@{name}"),
    ]
    .into_iter()
    .map(|cs| T_CS!(&cs))
    .find(is_defined_token)
  };
  let formatter = match formatter(format.trim()) {
    Some(formatter) => formatter,
    None => {
      Error!(
        "undefined",
        format.trim(),
        &s!("Undefined label format `{}'", format.trim())
      );
      formatter(default).unwrap_or_else(|| T_CS!(&s!("\\caption@labelformat@{default}")))
    },
  };
  let mut tokens = vec![formatter, T_BEGIN!(), T_END!(), T_BEGIN!()];
  tokens.extend(number.unlist());
  tokens.push(T_END!());
  Ok(Tokens::new(tokens))
}

/// The `labelformat` a raw caption3 v1.x keeps for `keys` (`CAPTION_<name>_labelformat`): its `\captionsetup[<name>]`
/// stores the options as the list `\caption@opt@<name>` (v1.8h:258-262), which subfig applies by `\caption@setoptions`
/// (through floatrow's `\caption@setfloattype`, subfig.sty:328-339), the least specific list first, and so takes off
/// `\caption@optlist` (v1.8h:321-336), whose leftovers are the end-of-document "Unused \captionsetup[<name>]" Warning.
/// The binding's keys are then never set: `[caption=false,labelformat=simple]{subfig}` under a shipped v1.8h and raw
/// floatrow printed "(a)" for "a" (the copy 2010.15148 2011.14129 2102.00283 2112.02137 2201.07802 ship).
fn v1_option_labelformat(keys: &[String]) -> Result<Option<String>> {
  let mut format = None;
  for key in keys.iter().rev() {
    let Some(name) = key
      .strip_prefix("CAPTION_")
      .and_then(|k| k.strip_suffix("_labelformat"))
    else {
      continue;
    };
    let Some(defn) = lookup_definition(&T_CS!(&s!("\\caption@opt@{name}")))? else {
      continue;
    };
    let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
      continue;
    };
    v1_remove_from_optlist(name)?;
    let text = body.to_string();
    let mut depth = 0usize;
    let mut start = 0;
    let mut items = Vec::new();
    for (i, c) in text.char_indices() {
      match c {
        '{' => depth += 1,
        '}' => depth = depth.saturating_sub(1),
        ',' if depth == 0 => {
          items.push(&text[start..i]);
          start = i + 1;
        },
        _ => {},
      }
    }
    items.push(&text[start..]);
    for item in items {
      if let Some((k, v)) = item.split_once('=')
        && k.trim() == "labelformat"
      {
        format = Some(
          v.trim()
            .trim_start_matches('{')
            .trim_end_matches('}')
            .trim()
            .to_string(),
        );
      }
    }
  }
  Ok(format.filter(|f| !f.is_empty()))
}

/// caption3 v1.8h:333-336 `\caption@removefromoptlist{<name>}`: `<name>` off the global `\caption@optlist`, its
/// `\caption@opt@<name>@lineno` undefined.
fn v1_remove_from_optlist(name: &str) -> Result<()> {
  let list = T_CS!("\\caption@optlist");
  if let Some(defn) = lookup_definition(&list)?
    && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
  {
    let text = body.to_string();
    let kept: Vec<&str> = text.split(',').filter(|item| item.trim() != name).collect();
    if kept.len() < text.split(',').count() {
      def_macro(
        list,
        None,
        ExpansionBody::Tokens(Tokens::new(Explode!(&kept.join(",")))),
        Some(ExpandableOptions {
          scope: Some(Scope::Global),
          ..ExpandableOptions::default()
        }),
      )?;
      let_definition(
        &T_CS!(&s!("\\caption@opt@{name}@lineno")),
        &T_CS!("\\@undefined"),
        Some(Scope::Global),
      );
    }
  }
  Ok(())
}

/// A class's own `\@makecaption` whose label is set in `font` and closed by `close`, the close set in the label's font
/// too when `close_in_font`: "**Figure 1.** …", the period in the bold (webofc.cls:788-812 `\@CaptionTitleFont #1
/// \@FloatCounterEnd\@FloatCounterSep` in one group, `\@FloatCounterSep` ". ", :786), or "**Figure 1**. …", the period
/// after it (jinstpub.sty:362-378 `\textbf{\figurename\nobreakspace\thefigure}` with `#1. #2`): the class's caption
/// format `\lx@makecaption` (latex_constructs_rust_only.rs), which the figure's and table's title formats
/// (`\format@title@<type>`, their label font `\fnum@font@<type>`, sect09.rs) and every other kernel float's
/// (newfloat_sty.rs, listings_sty.rs) take, installed as [`class_makecaption`] installs it. The kernel's caption keeps
/// LaTeXML's own `\@makecaption`, so the class's label format was "Figure 1:" (2610.23498 webofc, 2006.05543 jinstpub).
/// The font is the class's caption font, set only under [`CLASS_CAPTION_FONTS`]; without it the label is unstyled and
/// its close the tag's ("Figure 1" closed by ". ").
pub fn class_makecaption_label(font: &str, close: &str, close_in_font: bool) -> Result<()> {
  let font = if class_caption_fonts() { font } else { "" };
  // (the label, `\lx@fnum@@`'s own group in `font`; with the close's text after it in a group of that font, its trailing
  // space the tag's close)
  let (label, close) = if close_in_font && !font.is_empty() {
    let text = close.trim_end();
    (
      s!(r"{{{font}\lx@fnum@@{{##1}}{text}}}"),
      &close[text.len()..],
    )
  } else {
    (s!(r"\lx@fnum@@{{##1}}"), close)
  };
  class_makecaption(&s!(
    r"\def\fnum@font@float{{{font}}}\def\fnum@font@figure{{{font}}}\def\fnum@font@table{{{font}}}%
\long\def\lx@makecaption##1##2{{\lx@tag[][{close}]{{{label}}}##2}}%
\long\def\format@title@figure##1{{\lx@makecaption{{figure}}{{##1}}}}%
\long\def\format@title@table##1{{\lx@makecaption{{table}}{{##1}}}}"
  ))
}

/// Install `code`, a class's own `\@makecaption` (its `\lx@makecaption`, latex_constructs_rust_only.rs, and the figure's
/// and table's formats, `\format@title@<type>`, with their fonts; a macro parameter written `##1`), at
/// `\begin{document}` unless the document loaded caption, which replaces the class's `\@makecaption` — caption's kernel
/// alone (`\lx@caption@kernel@only`: floatrow.sty:39, subfig's `caption=false`) keeps it. Callers:
/// [`class_makecaption_label`] (webofc, jinstpub, ieeeaccess, ieeeoj, ieeetj), jfm_cls.rs, ieeetran_cls.rs. Guards
/// `perfect_kernel_batch78a::jfm_copy_caption_yields_to_caption_loaders`,
/// `perfect_kernel_batch78y::ieeetran_caption_yields_to_caption`.
///
/// A figure or table that float.sty restyled (`\restylefloat{table}`, float_sty.rs `record_float_style`) keeps the
/// format it had: its captions are float.sty's `\float@caption` (float.sty:37-52), not the class's `\@makecaption`
/// (2006.08364 under IEEEtran: "TABLE I: List of …" on one line; `\lx@class@floatsty@kept`).
pub fn class_makecaption(code: &str) -> Result<()> {
  // (the restyled types' formats, saved before the class's code and restored after it)
  DefMacro!("\\lx@class@floatsty@kept{}", sub[(code)] {
    let restyled: Vec<&str> =
      ["figure", "table"].into_iter().filter(|ty| lookup_bool(&s!("float@style@{ty}"))).collect();
    let keep = |from: &str, to: &str| -> String {
      restyled.iter().map(|ty| s!(r"\let\{to}{ty}\{from}{ty}")).collect()
    };
    let mut tokens = TokenizeInternal!(TeXString::assembled(keep("format@title@", "lx@floatsty@format@"))).unlist();
    tokens.extend(code.unlist());
    tokens.extend(TokenizeInternal!(TeXString::assembled(keep("lx@floatsty@format@", "format@title@"))).unlist());
    Ok(Tokens::new(tokens))
  });
  RawTeX!(&s!(
    r"\def\lx@class@captionformat{{\lx@class@floatsty@kept{{{code}}}}}
\AtBeginDocument{{\@ifpackageloaded{{caption}}%
{{\@ifundefined{{lx@caption@kernel@only}}{{}}{{\lx@class@captionformat}}}}{{\lx@class@captionformat}}}}"
  ));
  Ok(())
}
