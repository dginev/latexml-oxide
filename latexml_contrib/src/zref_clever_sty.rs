//! zref-clever.sty — `\zcref{sec:a}` → "section 1". The raw package runs; at each `\label` the type it records names
//! the labelled object through tags, and `\zcref` emits `ltx:ref`s that post fills, as cleveref_sty.rs does
//! (OXIDIZED_DESIGN_DIVERGENCES #1309). What differs between zref-clever versions is each version range's own
//! `\lx@zcref@…@v<range>` internal, the public names made those of the loaded version by one dispatch on its date.
//! Witnesses 2607.04828, 2601.16039, 2603.12258, 2604.09135, 2604.12359, 2607.12895.
use latexml_engine::latex_constructs::{
  external_ref_properties, label_tags_into_object, label_tags_properties,
};
use latexml_package::prelude::*;

/// The tag roles a label gives its object, in the order `\lx@zcref@labeltype` builds them, each read from its
/// `\l__lxzcref_<role>_tl`; `zctype` is the type itself, which no reference prints and post's runs are of
/// (crossref.rs `zcref_plan`).
const ZCREF_ROLES: [&str; 8] = [
  "zcname",
  "zcnames",
  "zcnamecap",
  "zcnamescap",
  "zcnamelc",
  "zcnameslc",
  "zcnum",
  "zctype",
];

LoadDefinitions!({
  InputDefinitions!("zref-clever", noltxml => true, extension => Some(Cow::Borrowed("sty")), handleoptions => true);
  // The binding's code for every version from 0.4.0, then each version range's own internals, then one dispatch on the
  // version loaded that makes the public names those internals or steps aside (BM's design, DG 2026-12-17;
  // OXIDIZED_DESIGN_DIVERGENCES #1309). Label time: the label's type and its names, as zref-clever reads them for a
  // reference (zref-clever.sty:3960-4005 the options, :4938-5110 the name), under its own label hook switch
  // (:2477-2482).
  RawTeX!(
    r"\ExplSyntaxOn
\tl_new:N \l__lxzcref_type_tl
\tl_new:N \l__lxzcref_tmp_tl
\tl_new:N \l__lxzcref_format_tl
\tl_new:N \l__lxzcref_variant_tl
\bool_new:N \l__lxzcref_cap_bool
\bool_new:N \l__lxzcref_abbrev_bool
\seq_new:N \l__lxzcref_bounds_seq
\clist_map_inline:nn { zcname, zcnames, zcnamecap, zcnamescap, zcnamelc, zcnameslc, zcnum, zctype, form, formfirst,
  typeset }
  { \tl_new:c { l__lxzcref_#1_tl } }
% `<variant>-` before a language's name, the variant the label's language settings left (`\lx@zcref@label@…`)
\cs_new:Npn \__lxzcref_variant: { \tl_if_empty:NF \l__lxzcref_variant_tl { \l__lxzcref_variant_tl - } }
\cs_new_protected:Npn \__lxzcref_name:nnN #1#2#3
  {
    \__zrefclever_opt_tl_get:cNF
      { \__zrefclever_opt_varname_type:een { \l__lxzcref_type_tl } {#1} { tl } } #3
      {
        \tl_if_empty:nTF {#2}
          { \__lxzcref_lang_name:nNF {#1} #3 { \tl_clear:N #3 } }
          {
            \__zrefclever_opt_tl_get:cNF
              { \__zrefclever_opt_varname_type:een { \l__lxzcref_type_tl } {#2} { tl } } #3
              { \__lxzcref_lang_name:nNF {#1} #3 { \__lxzcref_lang_name:nNF {#2} #3 { \tl_clear:N #3 } } }
          }
      }
  }
\cs_new_protected:Npn \__lxzcref_lang_name:nNF #1#2#3
  {
    \__zrefclever_opt_tl_get:cNF
      {
        \__zrefclever_opt_varname_lang_type:eeen { \l__zrefclever_ref_language_tl } { \l__lxzcref_type_tl }
          { \__lxzcref_variant: #1 } { tl }
      }
      #2 {#3}
  }
\cs_new_protected:Npn \__lxzcref_names:Nn #1#2
  {
    \bool_lazy_and:nnTF { \l__lxzcref_abbrev_bool } { ! \l__zrefclever_noabbrev_first_bool }
      { \__lxzcref_name:nnN { \l__lxzcref_format_tl - #2 - ab } { \l__lxzcref_format_tl - #2 } #1 }
      { \__lxzcref_name:nnN { \l__lxzcref_format_tl - #2 } { } #1 }
  }
% The label's names under `#1`, the version's variant setting (`\lx@zcref@label@…`)
\cs_new_protected:Npn \__lxzcref_label:N #1
  {
    \group_begin:
      \protected@edef \l__lxzcref_type_tl { \zref@getcurrent { zc@type } }
      \__zrefclever_process_language_settings:
      \tl_set_eq:NN \l__lxzcref_variant_tl #1
      \__zrefclever_get_rf_opt_bool:nneeN { cap } { false } { \l__lxzcref_type_tl }
        { \l__zrefclever_ref_language_tl } \l__lxzcref_cap_bool
      \__zrefclever_get_rf_opt_bool:nneeN { abbrev } { false } { \l__lxzcref_type_tl }
        { \l__zrefclever_ref_language_tl } \l__lxzcref_abbrev_bool
      \bool_if:NTF \l__lxzcref_cap_bool
        { \tl_set:Nn \l__lxzcref_format_tl { Name } }
        { \tl_set:Nn \l__lxzcref_format_tl { name } }
      \__lxzcref_names:Nn \l__lxzcref_zcname_tl { sg }
      \__lxzcref_names:Nn \l__lxzcref_zcnames_tl { pl }
      \__lxzcref_name:nnN { Name-sg } { } \l__lxzcref_zcnamecap_tl
      \__lxzcref_name:nnN { Name-pl } { } \l__lxzcref_zcnamescap_tl
      \__lxzcref_name:nnN { name-sg } { } \l__lxzcref_zcnamelc_tl
      \__lxzcref_name:nnN { name-pl } { } \l__lxzcref_zcnameslc_tl
      \__zrefclever_get_rf_opt_seq:neeN { refbounds-first-sg } { \l__lxzcref_type_tl }
        { \l__zrefclever_ref_language_tl } \l__lxzcref_bounds_seq
      \int_compare:nNnTF { \seq_count:N \l__lxzcref_bounds_seq } = { 4 }
        {
          \tl_set:Ne \l__lxzcref_zcnum_tl
            {
              \seq_item:Nn \l__lxzcref_bounds_seq { 1 }
              \seq_item:Nn \l__lxzcref_bounds_seq { 2 }
              \exp_not:N \lx@zcref@numbermark
              \seq_item:Nn \l__lxzcref_bounds_seq { 3 }
              \seq_item:Nn \l__lxzcref_bounds_seq { 4 }
            }
        }
        { \tl_set:Nn \l__lxzcref_zcnum_tl { \lx@zcref@numbermark } }
      \tl_set_eq:NN \l__lxzcref_zctype_tl \l__lxzcref_type_tl
      \lx@zcref@labeltype
    \group_end:
  }
\cs_new_protected:Npn \lx@zcref@refs #1#2
  {
    \tl_clear:N \l__lxzcref_form_tl
    \__zrefclever_opt_bool_if_set:cTF { \__zrefclever_opt_varname_general:nn { cap } { bool } }
      {
        \bool_if:cTF { \__zrefclever_opt_varname_general:nn { cap } { bool } }
          { \tl_set:Nn \l__lxzcref_form_tl { cap } }
          { \tl_set:Nn \l__lxzcref_form_tl { lc } }
      }
      { }
    \tl_set_eq:NN \l__lxzcref_formfirst_tl \l__lxzcref_form_tl
    \bool_if:NT \l__zrefclever_capfirst_bool { \tl_set:Nn \l__lxzcref_formfirst_tl { cap } }
    \bool_if:NTF \l__zrefclever_typeset_name_bool
      {
        \bool_if:NTF \l__zrefclever_typeset_ref_bool
          { \tl_set:Nn \l__lxzcref_typeset_tl { both } }
          { \tl_set:Nn \l__lxzcref_typeset_tl { name } }
      }
      { \tl_set:Nn \l__lxzcref_typeset_tl { ref } }
    \use:e
      {
        \exp_not:N \lx@zcref@list { \exp_not:V \l__lxzcref_formfirst_tl } { \exp_not:V \l__lxzcref_form_tl }
          { \exp_not:V \l__lxzcref_typeset_tl }
      }
      {#1} {#2}
  }
\cs_new_protected:Npn \lx@zcref@sep #1
  {
    \__zrefclever_get_rf_opt_tl:neeN {#1} { } { \l__zrefclever_ref_language_tl } \l__lxzcref_tmp_tl
    \l__lxzcref_tmp_tl
  }
% The `e` variants the binding calls, for every version it binds: 0.4.0-0.4.2 (2023-06-14 to 2023-08-14) have the
% option getters and the language-file loader only as `x` variants, 0.4.3 on as `e` (its CHANGELOG: prefer e-type
% expansion), and `\tl_set:Ne` may postdate the 2023-06-01 kernel 0.4.0 accepts (l3kernel 2023-10-10: x- to e-type).
% An existing variant stands (l3expan.dtx:96), so a copy whose date names a later range than its code gets them too.
\cs_new_protected:Npn \lx@zcref@evariants
  {
    \cs_generate_variant:Nn \tl_set:Nn { Ne }
    \cs_generate_variant:Nn \__zrefclever_get_rf_opt_bool:nnnnN { nneeN }
    \cs_generate_variant:Nn \__zrefclever_get_rf_opt_seq:nnnN { neeN }
    \cs_generate_variant:Nn \__zrefclever_get_rf_opt_tl:nnnN { neeN }
    \cs_generate_variant:Nn \__zrefclever_provide_langfile:n { e }
  }
% The label time of 0.4.x, whose variant (a german case) setting 0.5.0 renamed from `decl_case` to `variant` (CHANGELOG
% 0.5.0: declension/case/d to variants/variant/v; 0.4.3 zref-clever.sty:874-898, 5085-5090; 0.5.1 :874-911,
% 5068-5072), and of 0.5.x. (A reference's own `v=`/`d=` is not seen: the names are fixed at the label.)
\cs_new_protected:Npn \lx@zcref@label@vIV { \__lxzcref_label:N \l__zrefclever_ref_decl_case_tl }
\cs_new_protected:Npn \lx@zcref@label@vV { \__lxzcref_label:N \l__zrefclever_ref_variant_tl }
% The public names and the label hook, with the version's label time `#1`.
\cs_new_protected:Npn \__lxzcref_bind:N #1
  {
    \lx@zcref@evariants
    \cs_gset_eq:NN \lx@zcref@label #1
    \AddToHookWithArguments { label } [ lx@zcref ]
      { \bool_if:NT \l__zrefclever_labelhook_bool { \lx@zcref@label } }
    \cs_set_eq:NN \zcref \lx@zcref@zcref
    \cs_set_eq:NN \zcpageref \lx@zcref@zcpageref
  }
\ExplSyntaxOff"
  );

  // The object the label names takes its names and number (`ZCREF_ROLES`), each a tag built as `\lx@make@tags` builds
  // the object's own, unless an earlier label gave it them (`label_tags_into_object`). A type with no name gives no
  // name tag: the reference prints the number alone, where zref-clever prints "?? 1" with its `missing-name` warning
  // (:4872-4875, :5085-5090; OXIDIZED_DESIGN_DIVERGENCES #1309).
  DefConstructor!("\\lx@zcref@labeltype", sub[document, _args, props] {
    label_tags_into_object(document, props, &ZCREF_ROLES, false)?;
  },
  reversion => "",
  // (a label makes no box, as the kernel's `\lx@label`: KNOWN_PERL_ERRORS #1144)
  sizer => 0,
  properties => sub[_args] {
    let mut tags = Vec::with_capacity(ZCREF_ROLES.len());
    for role in ZCREF_ROLES {
      let mut tokens = TokenizeInternal!(r"\begingroup\let~\lx@tag@texttilde").unlist();
      tokens.extend([T_CS!("\\lx@tag@intags"), T_OTHER!("[")]);
      tokens.extend(ExplodeText!(role));
      tokens.extend([T_OTHER!("]"), T_BEGIN!(), T_CS!(s!("\\l__lxzcref_{role}_tl")), T_END!(), T_CS!("\\endgroup")]);
      tags.push(Digest!(Tokens::new(tokens))?);
    }
    Ok(label_tags_properties(tags))
  });
  // Where `zcnum` prints the object's number (`label_tags_into_object` puts its refnum there).
  DefConstructor!(
    "\\lx@zcref@numbermark",
    "<ltx:text class='ltx_cref_number_mark'/>"
  );

  // zref-clever.sty:3460-3506: the reference keys set in a group, its language file provided, then the references.
  // (robust, as `\NewDocumentCommand` makes it)
  DefMacro!("\\lx@zcref@zcref OptionalMatch:* [] Semiverbatim", sub[args] { Ok(zcref_call("\\zcref", args)) }, protected => true);
  // zref-clever.sty:3507-3514 `\zcpageref` is `\zcref[ref=page]`: LaTeXML has no pages, the reference is `\zcref`'s,
  // as `\cpageref` is `\cref` (Perl cleveref.sty.ltxml:93-94) and `\pageref` is `\ref` (sect11.rs).
  DefMacro!("\\lx@zcref@zcpageref OptionalMatch:* [] Semiverbatim", sub[args] {
    Ok(zcref_call("\\zcpageref", args))
  }, protected => true);
  // The call as the author wrote it, for the `tex` of a formula holding it; the references revert to nothing.
  DefConstructor!("\\lx@zcref@source Undigested", "", reversion => "#1", sizer => 0);

  // The references of one `\zcref`: `{<first form>}{<form>}{<typeset>}{<star>}{<labels>}`, the name form of the
  // first type and of the others (empty: the one the label chose; `cap`, `lc`: a reference's `cap`, `nocap`; `S` the
  // first's) and zref-clever's `typeset` (`both`, `ref`, `name`).
  DefMacro!("\\lx@zcref@list{}{}{}{} Semiverbatim", sub[(first, form, typeset, star, labels)] {
    let forms = [first.to_string(), form.to_string()];
    Ok(zcref_list(&star, &forms, &typeset.to_string(), &labels.to_string()))
  });
  // A list of several, which post names per run of one type (crossref.rs `settle_zcref_runs`, a copy of it
  // `filled_zcref_list`): its references and, between two, a slot holding each separator zref-clever may put there
  // (`ZCREF_SEPARATORS`); without post, all six show.
  DefConstructor!("\\lx@zcref@runs{}", "<ltx:text class='ltx_zcref_list'>#1</ltx:text>",
    enter_horizontal => true, reversion => "");
  DefConstructor!("\\lx@zcref@slot{}", "<ltx:text class='ltx_zcref_sep'>#1</ltx:text>", reversion => "");
  DefConstructor!("\\lx@zcref@alt{}{}", "<ltx:text class='ltx_zcref_#1'>#2</ltx:text>", reversion => "");

  // One reference, its `show` the target's tags (crossref.rs `generate_ref_aux`; `|` an alternative, the kernel's
  // `refnum` where the target took no names). A label only another document holds prints the text xr imported for it
  // (`external_ref_properties`), as `\ref` does.
  DefConstructor!("\\lx@zcref OptionalMatch:* Semiverbatim Semiverbatim",
  "?#reftext(<ltx:ref class='#refclass' labelref='#label' show='#show' ?#refhref(href='#refhref')() \
   _force_font='true'>#reftext</ltx:ref>)(<ltx:ref labelref='#label' show='#show' ?#1(class='ltx_nolink')() \
   _force_font='true'/>)",
  enter_horizontal => true,
  reversion => "",
  properties => sub[args] {
    let show = args[1].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let raw = args[2].as_ref().map(|a| a.to_string()).unwrap_or_default();
    let label = clean_label(raw.trim(), None).to_string();
    let mut props = stored_map!("label" => label.clone(), "show" => show);
    external_ref_properties(&label, args[0].is_some(), &mut props)?;
    Ok(props)
  });

  // The binding stepping aside: one Info, naming the version as `\ProvidesExplPackage` writes it in
  // `\ver@zref-clever.sty` ("<date> v<version> <description>", expl3.ltx:56-59) and what it lacks.
  DefPrimitive!("\\lx@zcref@stepaside{}", sub[(lacks)] {
    let provided = T_CS!("\\ver@zref-clever.sty");
    let provided = if IsDefined!(&provided) {
      Expand!(Tokens!(provided)).to_string()
    } else {
      String::new()
    };
    let version = provided
      .split_whitespace()
      .find(|word| {
        word
          .strip_prefix('v')
          .is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit()))
      })
      .unwrap_or(provided.trim());
    let version = if version.is_empty() { String::new() } else { s!(" {version}") };
    Info!(
      "bindings",
      "zref-clever.sty",
      s!("zref-clever.sty{version} is interpreted raw, not by its native binding: it has no {lacks}")
    );
  });

  // The dispatch, by the date the loaded version provides (BM's design, DG 2026-12-17; OXIDIZED_DESIGN_DIVERGENCES
  // #1309): 0.5.0 (2024-11-25) and later bind `vV`, 0.4.0 (2023-06-14) to 0.4.9 `vIV` (the 2023-11-14 test, 0.4.3's
  // switch from `x` to `e` variants, binds the same, as every bound range makes the `e` variants). Before 0.4.0's
  // `labelhook` `\label` makes no zref label (pdflatex "??" for a `\zcref` of a `\label`), and a copy providing no date
  // (`\@ifpackagelater` reads it as 0) names no version: the raw package runs alone, the binding's internals bound to
  // nothing, with one Info.
  RawTeX!(
    r"\ExplSyntaxOn
\@ifpackagelater { zref-clever } { 2024/11/25 }
  { \__lxzcref_bind:N \lx@zcref@label@vV }
  {
    \@ifpackagelater { zref-clever } { 2023/11/14 }
      { \__lxzcref_bind:N \lx@zcref@label@vIV }
      {
        \@ifpackagelater { zref-clever } { 2023/06/14 }
          { \__lxzcref_bind:N \lx@zcref@label@vIV }
          {
            \@ifpackagelater { zref-clever } { 2021/11/24 }
              { \lx@zcref@stepaside { \l__zrefclever_labelhook_bool } }
              { \lx@zcref@stepaside { date } }
          }
      }
  }
\ExplSyntaxOff"
  );
});

/// `\zcref*[<options>]{<labels>}` as zref-clever runs it (zref-clever.sty:3460-3471): in a group, its reference keys
/// set, the reference language's file provided and its settings processed, then the references (`\lx@zcref@refs`);
/// the call itself first, as its reversion (`\lx@zcref@source`).
fn zcref_call(command: &str, args: Vec<ArgWrap>) -> Tokens {
  let star = !args[0].is_none();
  let mut args = args.into_iter().skip(1);
  let options = args.next().and_then(|a| a.owned_tokens());
  let labels = args
    .next()
    .and_then(|a| a.owned_tokens())
    .unwrap_or_default();
  let mut tokens = vec![T_CS!("\\lx@zcref@source"), T_BEGIN!(), T_CS!(command)];
  if star {
    tokens.push(T_OTHER!("*"));
  }
  if let Some(options) = &options {
    tokens.push(T_OTHER!("["));
    tokens.extend(options.unlist_ref().iter().cloned());
    tokens.push(T_OTHER!("]"));
  }
  tokens.push(T_BEGIN!());
  tokens.extend(labels.unlist_ref().iter().cloned());
  tokens.extend([T_END!(), T_END!()]);
  tokens.extend([T_CS!("\\group_begin:"), T_CS!("\\keys_set:nn"), T_BEGIN!()]);
  tokens.extend(ExplodeText!("zref-clever/reference"));
  tokens.extend([T_END!(), T_BEGIN!()]);
  tokens.extend(options.unwrap_or_default().unlist());
  tokens.extend([
    T_END!(),
    T_CS!("\\__zrefclever_provide_langfile:e"),
    T_BEGIN!(),
  ]);
  tokens.extend([T_CS!("\\l__zrefclever_ref_language_tl"), T_END!()]);
  tokens.extend([
    T_CS!("\\__zrefclever_process_language_settings:"),
    T_CS!("\\lx@zcref@refs"),
    T_BEGIN!(),
  ]);
  if star {
    tokens.push(T_OTHER!("*"));
  }
  tokens.extend([T_END!(), T_BEGIN!()]);
  tokens.extend(labels.unlist());
  tokens.extend([T_END!(), T_CS!("\\group_end:")]);
  Tokens::new(tokens)
}

/// The separators zref-clever puts between two references of one type and between two types (zref-clever.sty:
/// 3940-3955, 3850-3861), each in every slot of a list for post to choose from.
const ZCREF_SEPARATORS: [&str; 6] = [
  "pairsep", "listsep", "lastsep", "tpairsep", "tlistsep", "tlastsep",
];

/// The references of one `\zcref` (`\lx@zcref@list`), each showing its target's singular name (`forms[0]`'s for the
/// first, `forms[1]`'s for the rest; `noname`: no name; `noref`: the name alone) and number. Several are a
/// `\lx@zcref@runs` with a `\lx@zcref@slot` between two: post names each run of one type once, in the plural for
/// several, and picks the slots' separators (crossref.rs `settle_zcref_runs`), as the types are known only there.
fn zcref_list(star: &Tokens, forms: &[String; 2], typeset: &str, labels: &str) -> Tokens {
  let labels = clist_items(labels);
  let name = |index: usize| {
    let form = &forms[usize::from(index > 0)];
    match form.trim() {
      "cap" => "zcnamecap",
      "lc" => "zcnamelc",
      _ => "zcname",
    }
  };
  let mut tokens = Vec::new();
  for (index, label) in labels.iter().enumerate() {
    let show = match typeset.trim() {
      "name" => name(index).to_string(),
      "ref" => "zcnum|refnum".to_string(),
      _ => s!("{}~zcnum|refnum", name(index)),
    };
    if index > 0 {
      tokens.extend([T_CS!("\\lx@zcref@slot"), T_BEGIN!()]);
      for separator in ZCREF_SEPARATORS {
        tokens.extend([T_CS!("\\lx@zcref@alt"), T_BEGIN!()]);
        tokens.extend(ExplodeText!(separator));
        tokens.extend([T_END!(), T_BEGIN!(), T_CS!("\\lx@zcref@sep"), T_BEGIN!()]);
        tokens.extend(ExplodeText!(separator));
        tokens.extend([T_END!(), T_END!()]);
      }
      tokens.push(T_END!());
    }
    tokens.push(T_CS!("\\lx@zcref"));
    tokens.extend(star.unlist_ref().iter().cloned());
    tokens.push(T_BEGIN!());
    tokens.extend(ExplodeText!(&show));
    tokens.extend([T_END!(), T_BEGIN!()]);
    tokens.extend(ExplodeText!(label));
    tokens.push(T_END!());
  }
  if labels.len() > 1 {
    tokens.insert(0, T_CS!("\\lx@zcref@runs"));
    tokens.insert(1, T_BEGIN!());
    tokens.push(T_END!());
  }
  Tokens::new(tokens)
}

/// The items of a comma list as `\seq_set_from_clist:Nn` reads it (zref-clever.sty:3466; l3clist): split at the
/// commas outside braces, each item trimmed of spaces and stripped of one brace group around it, empty items dropped
/// (`\cref{{par:touch}}` under `\newcommand{\cref}[1]{\zcref{#1}}`: the label `par:touch`, 2603.12258).
fn clist_items(list: &str) -> Vec<&str> {
  let (mut items, mut depth, mut start) = (Vec::new(), 0usize, 0);
  for (at, c) in list.char_indices() {
    match c {
      '{' => depth += 1,
      '}' => depth = depth.saturating_sub(1),
      ',' if depth == 0 => {
        items.push(&list[start..at]);
        start = at + 1;
      },
      _ => {},
    }
  }
  items.push(&list[start..]);
  items
    .into_iter()
    .map(|item| {
      let item = item.trim();
      match item
        .strip_prefix('{')
        .and_then(|inner| inner.strip_suffix('}'))
      {
        Some(inner) if one_group(inner) => inner,
        _ => item,
      }
    })
    .filter(|item| !item.is_empty())
    .collect()
}

/// Whether `inner`, the text between an item's first `{` and last `}`, keeps them one group: its braces balance
/// without closing the outer one (`{a}{b}` is two groups, kept as it is).
fn one_group(inner: &str) -> bool {
  let mut depth = 0usize;
  for c in inner.chars() {
    match c {
      '{' => depth += 1,
      '}' if depth == 0 => return false,
      '}' => depth -= 1,
      _ => {},
    }
  }
  depth == 0
}

#[cfg(test)]
mod tests {
  use super::clist_items;

  #[test]
  fn clist_items_as_l3clist_reads_them() {
    assert_eq!(clist_items(" sec:a , sec:b "), ["sec:a", "sec:b"]);
    assert_eq!(clist_items("{par:touch}"), ["par:touch"]);
    assert_eq!(clist_items("{a,b},c,,"), ["a,b", "c"]);
    assert_eq!(clist_items("{a}{b}"), ["{a}{b}"]);
    assert!(clist_items(" ").is_empty());
  }
}
