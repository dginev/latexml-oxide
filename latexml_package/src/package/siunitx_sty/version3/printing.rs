//! Printing: a number or a unit is a formula in text mode too, and takes in the math a unit's own ink opens.

/// `\__siunitx_print_number:n` (siunitx.sty:5152), `\__siunitx_print_unit:n` (:5159), `\siunitx_print_text:n` (:5359),
/// `\__siunitx_print_math_text_setup:` (:5249), and the units' own ink, `\__siunitx_unit_format_literal:n` (:6805) and
/// `\__siunitx_unit_parse_unit:Nn` (:7029).
pub(super) const PRINTING: &str = r#"\ExplSyntaxOn
% a unit written with its own math (`$\mu$s`), which text mode allows: all of it is one formula here;
% a box's own formula (`\mbox{keV${}_{ee}$}`, 2108.09405) stays
\cs_new_protected:Npn \lxs_no_shift:Nn #1#2
  {
    \str_if_in:nnTF {#2} { $ }
      {
        \tl_set:Nn \l_lxs_n_tl {#2}
        \tl_remove_all:Nn \l_lxs_n_tl { $ }
        \use:x { \exp_not:n {#1} { \exp_not:V \l_lxs_n_tl } }
      }
      { #1 {#2} }
  }
\cs_new_eq:NN \lxs_literal:n \__siunitx_unit_format_literal:n
\cs_set_protected:Npn \__siunitx_unit_format_literal:n { \lxs_no_shift:Nn \lxs_literal:n }
\cs_new_eq:NN \lxs_print_number:n \__siunitx_print_number:n
\cs_set_protected:Npn \__siunitx_print_number:n { \lxs_no_shift:Nn \lxs_print_number:n }
\cs_new_eq:NN \lxs_print_unit:n \__siunitx_print_unit:n
\bool_new:N \l_lxs_in_unit_bool
\cs_set_protected:Npn \__siunitx_print_unit:n #1
  { \group_begin: \bool_set_true:N \l_lxs_in_unit_bool \lxs_print_unit:n {#1} \group_end: }
\cs_new_eq:NN \lxs_parse_ink:Nn \__siunitx_unit_parse_unit:Nn
\cs_set_protected:Npn \__siunitx_unit_parse_unit:Nn #1 { \lxs_no_shift:Nn { \lxs_parse_ink:Nn #1 } }
% #1 the axes of the text's font a number keeps: \siunitx_print_text:n (siunitx.sty:5359) resets the others, a bold series
% in math is a math version (:5180-5225); a box of text would hide the formula
\cs_new_protected:Npn \lxs_font:nn #1#2
  {
    \lxs_math:n
      {
        \bool_lazy_or:nnTF { \l_lxs_in_unit_bool } { \tl_if_empty_p:n {#1} } {#2}
          { \use:c { lx@six@font } {#1} {#2} }
      }
  }
\cs_generate_variant:Nn \lxs_font:nn { e }
\cs_set_protected:Npn \siunitx_print_text:n
  {
    \lxs_font:en
      {
        \bool_if:NF \l__siunitx_print_text_series_bool { s }
        \bool_if:NF \l__siunitx_print_text_family_bool { f }
        \bool_if:NF \l__siunitx_print_text_shape_bool { h }
      }
  }
\cs_set_protected:Npn \__siunitx_print_math_version:nn #1#2
  { \lxs_font:en { \str_if_eq:nnF {#1} { normal } { s } } { \__siunitx_print_math_auxii:n {#2} } }
\cs_generate_variant:Nn \__siunitx_print_math_version:nn { V }
\cs_set_protected:Npn \__siunitx_print_math_text_setup: { }
\ExplSyntaxOff"#;
