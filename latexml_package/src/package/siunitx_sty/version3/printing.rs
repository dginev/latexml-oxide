//! Printing: a number or a unit is a formula in text mode too, and takes in the math its own ink opens (`\lxs_math:n`).

/// `\__siunitx_print_unit:n` (siunitx.sty:4782), `\siunitx_print_text:n` (:4992) and
/// `\__siunitx_print_math_text_setup:` (:4879).
pub(super) const PRINTING: &str = r#"\ExplSyntaxOn
\cs_new_eq:NN \lxs_print_unit:n \__siunitx_print_unit:n
\bool_new:N \l_lxs_in_unit_bool
\cs_set_protected:Npn \__siunitx_print_unit:n #1
  { \group_begin: \bool_set_true:N \l_lxs_in_unit_bool \lxs_print_unit:n {#1} \group_end: }
% #1 the axes of the font around it a number or a unit keeps: \siunitx_print_text:n (siunitx.sty:4992) resets the others, a
% bold series in math is a math version (:4806-4855); a box of text would hide the formula
\cs_new_protected:Npn \lxs_font:nn #1#2 { \lxs_math:n { \use:c { lx@six@font } {#1} {#2} } }
\cs_generate_variant:Nn \lxs_font:nn { e }
\cs_new:Npn \lxs_unit_flag: { \bool_if:NT \l_lxs_in_unit_bool { u } }
% the axes a text in the ink keeps (`\angstrom` is `\text{\AA}`), which \__siunitx_print_math_text_setup: gives it
\cs_new:Npn \lxs_text_flags:
  {
    \bool_if:NF \l__siunitx_print_text_series_bool { S }
    \bool_if:NF \l__siunitx_print_text_family_bool { F }
    \bool_if:NF \l__siunitx_print_text_shape_bool { H }
  }
\cs_new_protected:cpn { lx@six@unit@letters } #1
  { \tl_if_single_token:VT \l_siunitx_unit_font_tl { \exp_after:wN \cs_set_eq:NN \l_siunitx_unit_font_tl #1 } }
\prg_generate_conditional_variant:Nnn \tl_if_single_token:n { V } { T }
\cs_set_protected:Npn \siunitx_print_text:n
  {
    \lxs_font:en
      {
        n r \lxs_unit_flag: \lxs_text_flags:
        \bool_if:NF \l__siunitx_print_text_series_bool { s }
        \bool_if:NF \l__siunitx_print_text_family_bool { f }
        \bool_if:NF \l__siunitx_print_text_shape_bool { h }
      }
  }
% `mode = match` (`detect-all`) asks for the mode around the whole quantity (:4787), not for the formula opened for it here
\cs_set_protected:Npn \siunitx_print_match:n
  { \bool_lazy_and:nnTF { \mode_if_math_p: } { ! \l_lxs_text_around_bool } { \siunitx_print_math:n } { \siunitx_print_text:n } }
\cs_set_protected:Npn \__siunitx_print_math_version:nn #1#2
  { \lxs_font:en { \str_if_eq:nnTF {#1} { normal } { n } { s } } { \__siunitx_print_math_auxii:n {#2} } }
\cs_generate_variant:Nn \__siunitx_print_math_version:nn { V }
% siunitx asks `\fam` for the alphabet around it (`propagate-math-font`, :4929-4961), which is a font here
\cs_set_protected:Npn \__siunitx_print_math_auxiv:n
  { \lxs_font:en { \bool_if:NTF \l__siunitx_print_math_font_bool { p } { r } \lxs_unit_flag: \lxs_text_flags: } }
\cs_new_eq:NN \lxs_math_family:Nn \__siunitx_print_math_auxix:Nn
\cs_set_protected:Npn \__siunitx_print_math_auxix:Nn #1#2
  { \group_begin: \bool_if:NT \l_lxs_in_unit_bool { \use:c { lx@six@unit@letters } \use:n } \lxs_math_family:Nn #1 {#2} \group_end: }
\cs_set_protected:Npn \__siunitx_print_math_text_setup: { }
\ExplSyntaxOff"#;
