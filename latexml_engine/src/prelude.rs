//! Generic support layer for any LaTeXML binding file

pub use std::{
  borrow::Cow,
  collections::VecDeque,
  rc::Rc,
  str::FromStr,
  sync::{Arc, LazyLock},
};

// ------------------------------------------------------------------------------------------------
// ------------------------------------------------------------------------------------------------.

// Re-export the public API available in latexml_core
pub use latexml_core::binding::additions::*;
pub use latexml_core::binding::{
  content::*,
  virtual_files::{output_file_name, vfs_append_line, vfs_exists, vfs_read, vfs_store},
};
pub use latexml_core::{
  BoxOps,
  Core,
  TexMode,
  alignment::{
    Alignment, AlignmentConfig, TAKEN_AS_BOX,
    cell::Cell,
    join_rows, split_rows,
    template::{
      Align, NUMBER_ROW_PROPERTY, PRUNED_LAST_ROW_PROPERTY, PRUNED_NUMBER_ROW_PROPERTY,
      TAGGED_ROW_ATTRIBUTE, Template,
    },
  },
  binding::{
    counter::dialect::*,
    def::{
      dialect::*,
      macro_environment::{
        def_macro_environment, environment_end, environment_start, lock_against_files, unlock,
      },
      traits::*,
    },
  },
  common::{
    LabelMappingHook, arena,
    arena::*,
    cleaners::*,
    def_parser::{parse_parameters, parse_prototype},
    dimension::Dimension,
    float::{Float, floatformat},
    font,
    font::{Font, LettersClass},
    glue::Glue,
    locator::Locator,
    model,
    mudimension::MuDimension,
    muglue::MuGlue,
    number::Number,
    numeric_ops::{NumericOps, UNITY, UNITY_F64},
    object::Object,
    xml::XML_NS,
  },
  definition::{
    BeforeDigestClosure, ConditionalClosure, ConstructionClosure, Definition,
    DigestedReversionClosure, DigestionClosure, ExpansionBody, ExpansionClosure, FontClosure,
    FontDirective, PrimitiveBody, PrimitiveClosure, PrimitiveFn, PropertiesClosure,
    ReplacementClosure, Reversion,
    argument::ArgWrap,
    conditional::{Conditional, ConditionalOptions, ConditionalType},
    constructor::{ConstructorOptions, TexGroup},
    expandable::{Expandable, ExpandableOptions, robust_expansion, robust_inner_name},
    math_primitive::{MathPrimitive, MathPrimitiveOptions, math_code_meaning},
    primitive::{Primitive, PrimitiveOptions},
    register::{Register, RegisterType, RegisterValue},
  },
  digested::{Digested, DigestedData},
  document::{
    Document, StepKind,
    resource::*,
    tag::{TagOptionName, TagOptions},
  },
  gullet::*,
  keyval::KeyvalConfig,
  keyvals::{KeyVals, KeyvalsConfig},
  ligature::{FontTestClosure, Ligature, LigatureMatcher, MathLigatureOptions},
  list::List,
  mouth,
  mouth::{Mouth, MouthOptions},
  parameter::{
    BETWEEN_ALIGNMENT_ROWS, IN_EVERY_CELL, Parameter, Parameters, ReaderClosure, ReversionClosure,
    TestoptCall, drop_argument_tail, dropping_argument_tails, in_braced_read,
    is_implicit_begin_group, read_braced, read_braced_value, read_length_value,
    read_through_redefined_setlength,
  },
  pin,
  rewrite::{Rewrite, RewriteOptions},
  state::*,
  stomach::*,
  tbox::Tbox,
  token::*,
  tokens::{NO_TOKENS, TeXString, Tokens},
  // `CharCursor` is preluded on purpose: it is the shared answer to the
  // byte-index scanners this port keeps inheriting from Perl's
  // character-oriented string ops (WISDOM #70), so it should be the thing
  // a binding author reaches for without having to know the path.
  util::{char_cursor::CharCursor, pathname, radix},
  whatsit::Whatsit,
  *,
};
// Macros:
pub use latexml_core::{
  T_ACTIVE, T_ALIGN, T_ARG, T_BEGIN, T_COMMENT, T_CR, T_CS, T_LETTER, T_MARKER, T_MATH, T_OTHER,
  T_PARAM, T_SPACE, T_SUB, T_SUPER, Tokens,
};
pub use libxml::tree::{Namespace, Node, NodeType};
pub use log;
pub use regex::Regex;
pub use rustc_hash::FxHashMap as HashMap;

// (setup_binding_language is declared at the crate-root in lib.rs with
//  #[macro_use] so its #[macro_export]-ed macros are visible from every
//  engine module without `crate::DefMacro!` qualification. Keeping it
//  out of this prelude avoids a duplicate-definition error.)

// Export the engine-level API. After the latexml_engine extraction, the
// `engine` module is the crate itself — paths shorten by one hop.
pub use crate::base_utilities::*;
// Perl `DefAutoload($trigger, '<pkg>.sty.ltxml')` — the canonical lazy
// package-autoload primitive (clear-trigger-globally → load → hoist
// new defs to global → re-emit). Shared so bindings like `OmniBus.cls`
// route through the same loop-safe path instead of hand-rolling it.
pub use crate::symbol_fonts::declare_alphabet_digits;
pub use crate::{
  base_parameter_types::{tex_file_name, with_unexpandable_protect},
  latex_constructs::{
    EQUATIONROW_HOLDS, PICTURE_SIZE_DECLARED, PICTURE_SIZE_DRAWN, SUBEQUATION_ROLLBACK,
    begin_appendices, begin_length_reads, columns_follow_the_flag, content_read_page_length,
    declare_abstract_across_page, declare_bound_text_symbols, declare_capital_greek,
    declare_capital_greek_named, declare_column_before_title, declare_float_across_columns,
    declare_margin_float, declare_page_before_title, declare_page_unknown,
    declare_page_unknown_here, declare_page_unverified, declare_panel_body_size,
    declare_panel_floats_centred, declare_panel_page, declare_panel_paper,
    declare_panel_parbox_line, declare_panel_parbox_width, declare_panel_width,
    declare_standard_class_page, declare_titlepage_keeps_columns, declare_twocolumn_at_maketitle,
    end_appendices, end_content_length_reads, given_class_options, has_chapter_counter,
    hold_length_reads, is_document_class, keep_pending_next_numbers, kernel_chapter_with_warning,
    last_class_option, last_declared_class_option, leave_flag_to_copy, lengths_read_exactly,
    make_note_tags, note_aligned_line_end, note_box_measured, note_length_written,
    note_panel_own_width, note_panel_size_unstated, note_size_in_line, out_of_line_size,
    relocate_footnote, set_minipage_width, set_one_column_block_width, set_panel_page_twocolumn,
    set_text_block_width, sets_glue, standard_class_body_size, standard_class_ptsize,
    standard_class_twocolumn_page, start_appendices, state_class_page, tabular_bindings,
    take_page_of_copy, toc_select, withdraw_panel_floats_centred, withdraw_panel_page,
  },
  math_common::{augment_delimiter_properties, private_name, symbolic_font_size},
  tex::def_autoload,
  tex_box::{FramedOptions, framed_properties, is_indentation_bar, smash_properties},
  tex_registers::shorthand_def,
};

/// The value of a `SetlengthDimension` parameter (base_parameter_types.rs): a
/// `Dimension` read as latex.ltx's `\setlength` operand.
pub type SetlengthDimension = Dimension;
pub type TempboxaDimension = Dimension;
/// The value of a `SetlengthGlue` parameter: a `Glue` read as latex.ltx's
/// `\setlength` operand.
pub type SetlengthGlue = Glue;
// Note: `pub use crate::package::*` was here when the prelude lived in
// latexml_package; it doesn't apply at the engine layer (engine has zero
// references to package). The latexml_package prelude re-exports
// `latexml_engine::prelude::*` and adds its own `pub use crate::package::*`.

// Functions callable from constructor templates via &GetKeyVal(#1,key) syntax.
// Returns Option<Digested> to be compatible with both attribute (to_attribute/to_string)
// and body absorption (Into<Option<Digested>>) contexts in constructor templates.
#[allow(non_snake_case)]
pub fn GetKeyVal(keyval_opt: &Option<Digested>, key: &str) -> Option<Digested> {
  match keyval_opt {
    Some(digested) => match digested.data() {
      DigestedData::KeyVals(keyval) => keyval.get_value_digested(key).cloned(),
      _ => None,
    },
    _ => None,
  }
}

// ============================================================
// DEP-18/19/20 data-drive helpers — shared across all binding files
// (txfonts, mathabx, amssymb, math_common, biblatex, beamer, …).
// Each replaces a compile-time-inlined macro arm with a runtime call.
// LTO inlines the helper at each call site, so the binary impact is
// the same as a per-file copy; defining once here removes ~200
// source-level duplicates of the same body. See memory:
//   - wisdom_data_drive_min_call_sites (≥5 sites per file threshold)
//   - wisdom_helper_monomorphization_trap (no generic T: Into<X>)
// ============================================================

/// Whether the LaTeX counter `name` exists: latex.ltx's `\@ifundefined{c@#1}`
/// test in `\setcounter`/`\addtocounter` (:10115-10122).
pub fn counter_is_defined(name: &str) -> bool {
  lookup_register_definition(&T_CS!(s!("\\c@{name}"))).is_some()
}

/// A raw-loaded package's macro `cs` with every `from` token of its body `to` (a binding's patch of the package's own
/// code, held to the version that has it): false, nothing changed, where `cs` is no token-bodied macro or lacks `from`.
pub fn substitute_in_macro(cs: &str, from: &str, to: &str) -> Result<bool> {
  let cs = T_CS!(cs);
  let Some(Stored::Expandable(macro_)) = lookup_definition_stored(&cs)? else {
    return Ok(false);
  };
  let Some(ExpansionBody::Tokens(body)) = macro_.get_expansion() else {
    return Ok(false);
  };
  let (from, to) = (T_CS!(from), T_CS!(to));
  if !body.unlist_ref().contains(&from) {
    return Ok(false);
  }
  let tokens = body
    .unlist_ref()
    .iter()
    .map(|t| if *t == from { to } else { *t })
    .collect();
  // (the same definition — its flags, origin and locator — with the new body, in the scope it was made in)
  let mut patched = (*macro_).clone();
  patched.expansion = Some(ExpansionBody::Tokens(Tokens::new(tokens)));
  patched.plan = Default::default();
  patched.stored = Default::default();
  let scope = (!meaning_is_group_local(&cs)).then_some(Scope::Global);
  install_definition(Stored::Expandable(Rc::new(patched)), scope);
  Ok(true)
}

/// Empty-body `DefMacro!("\\cs[opt-spec]", "")` stub via runtime call.
pub fn def_macro_noop(proto: &str) -> Result<()> {
  let (cs_tok, params) = parse_prototype(proto, true)?;
  let body = mouth::tokenize_internal("");
  def_macro(cs_tok, params, ExpansionBody::Tokens(body), None)?;
  Ok(())
}

/// Identity `DefMacro!("\\cs{}", "#1")` — CS takes one mandatory arg
/// and expands to it unchanged.
pub fn def_macro_identity(proto: &str) -> Result<()> {
  let (cs_tok, params) = parse_prototype(proto, true)?;
  let body = mouth::tokenize_internal("#1");
  def_macro(cs_tok, params, ExpansionBody::Tokens(body), None)?;
  Ok(())
}

/// Empty-body `DefPrimitive!("\\cs[opt-spec]", None);` stub — Perl's undef body: an empty box
/// reverting to the call, its arguments included (Primitive.pm:74-76).
pub fn def_primitive_noop(proto: &str) -> Result<()> {
  let (cs_tok, params) = parse_prototype(proto, true)?;
  def_primitive(cs_tok, params, None, PrimitiveOptions::default())?;
  Ok(())
}

/// A primitive that lists a mark: an empty box, as [`def_primitive_noop`]'s, but a node (tex.web §141 `mark_node`), so
/// `\unskip` after it finds no glue.
pub fn def_mark(proto: &str) -> Result<()> {
  let (cs, params) = parse_prototype(proto, true)?;
  let body = move |args: Vec<ArgWrap>| -> Result<Vec<Digested>> {
    let args = args.iter().map(|arg| arg.revert().map(Some));
    let source = build_invocation(cs, args.collect::<Result<_>>()?)?;
    let props = stored_map!("isEmpty" => true, "isWhatsit" => true, "isMark" => true);
    Ok(vec![Digested::from(Tbox::new(
      pin!(""),
      None,
      None,
      source,
      props,
    ))])
  };
  let body = PrimitiveBody::Closure(Rc::new(body));
  def_primitive(cs, params, Some(body), PrimitiveOptions::default())
}

/// DEP-17 `DefMath!("\\cs", "char"[, role => "X"[, meaning => "Y"]])`
/// shape. 2-arg form: prototype includes the CS; params come from
/// `parse_prototype` (Some(empty)).
pub fn def_math_sym(
  cs: &str,
  present: &str,
  role: Option<&str>,
  meaning: Option<&str>,
) -> Result<()> {
  let (cs_tok, params) = parse_prototype(cs, true)?;
  let mut opts = MathPrimitiveOptions::default();
  if let Some(r) = role {
    opts.role = Some(r.to_string());
  }
  if let Some(m) = meaning {
    opts.meaning = Some(m.to_string());
  }
  def_math(cs_tok, params, present.to_string(), opts)?;
  Ok(())
}

/// DEP-17d `DefMath!("\\cs", None, "char"[, ...])` 3-arg form —
/// Token built directly via `T_CS!`, params stays None.
pub fn def_math_atom(
  cs: &str,
  present: &str,
  role: Option<&str>,
  meaning: Option<&str>,
) -> Result<()> {
  let cs_tok = T_CS!(cs);
  let mut opts = MathPrimitiveOptions::default();
  if let Some(r) = role {
    opts.role = Some(r.to_string());
  }
  if let Some(m) = meaning {
    opts.meaning = Some(m.to_string());
  }
  def_math(cs_tok, None, present.to_string(), opts)?;
  Ok(())
}
