//! Quantities: number, product and unit are one formula (`\SI{5}{m} < d`), a separate uncertainty in brackets or with the
//! unit repeated as `separate-uncertainty-units` says.

/// `\siunitx_quantity_print:nn` (siunitx.sty:7717) and `\siunitx_quantity:nn` (:7610).
pub(super) const QUANTITIES: &str = r#"\ExplSyntaxOn
\bool_new:N \l_lxs_text_around_bool
% a unit or an option may be written with its own math (`$\mu$s`), which text mode allows: all of it is one formula here
\cs_new_protected:Npn \lxs_math:n #1
  {
    \mode_if_math:TF { \group_begin: \lx@six@own@formula #1 \lx@six@own@formula@end \group_end: }
      { \lx@begin@inline@math \bool_set_true:N \l_lxs_text_around_bool \lx@six@own@formula #1 \lx@six@own@formula@end \lx@end@inline@math }
  }
\cs_set_protected:Npn \siunitx_quantity_print:nn #1#2
  {
    \tl_if_blank:nTF {#2} { \siunitx_print_number:n {#1} }
      { \tl_if_blank:nTF {#1} { \siunitx_print_unit:n {#2} }
          { \tl_if_head_eq_meaning:nNTF {#2} \lxs_recip:nn % 3/m, not 3 1/m (siunitx.sty:7718)
          { \lxs_math:n { \siunitx_print_unit:n { \lxs_over:nNnn { \siunitx_print_number:n {#1} } #2 } } }
          { \lxs_math:n { \lxs_infix:nnnx { \exp_args:NV \lxs_times:n \l__siunitx_quantity_product_tl } { } { } { {
              \exp_not:n { \siunitx_print_number:n {#1} } } { \exp_not:n { \siunitx_print_unit:n {#2} } } } } } } }
  }
\cs_generate_variant:Nn \siunitx_quantity_print:nn { nV , VV , eV , xV }
\cs_set_protected:Npn \siunitx_quantity:nn #1#2
  {
    \group_begin:
      \siunitx_unit_options_apply:n {#2}
      \tl_if_blank:nTF {#1}
        {
          \siunitx_unit_format:nN {#2} \l__siunitx_quantity_unit_tl
          \siunitx_print_unit:V \l__siunitx_quantity_unit_tl
        }
        {
          \bool_if:NTF \l_siunitx_number_parse_bool { \lxs_quantity:nn {#1} {#2} }
            {
              \siunitx_unit_format:nN {#2} \l__siunitx_quantity_unit_tl
              \siunitx_quantity_print:nV { \ensuremath {#1} } \l__siunitx_quantity_unit_tl
            }
        }
    \group_end:
  }
\cs_new_protected:Npn \lxs_quantity:nn #1#2
  {
    \bool_lazy_and:nnTF { \l__siunitx_quantity_uncert_repeat_bool }
      { \str_if_eq_p:ee { \l__siunitx_number_uncert_mode_str } { separate } }
      { \lxs_repeat:nn {#1}{#2} }
      {
        \bool_set_false:N \l_siunitx_number_bracket_ambiguous_bool
        \lxs_parse:nNTF {#1} \l__siunitx_quantity_number_tl
          {
            \use:c { __siunitx_quantity_parsed_ \l_siunitx_quantity_prefix_mode_tl :n } {#2}
            \bool_set_eq:NN \l_lxs_bracket_bool \l__siunitx_quantity_uncert_bracket_bool
            \siunitx_quantity_print:eV { \siunitx_number_output:N \l__siunitx_quantity_number_tl }
                \l__siunitx_quantity_unit_tl
          }
          { \lxs_refused:nn {#1} {#2} }
      }
  }
% a number version 3 refuses (`\lxs_refused:nN`); a product repeats the unit as `\qtyproduct` does
\cs_new_protected:Npn \lxs_refused:nn #1#2
  {
    \protected@edef \l_lxs_in_tl {#1}
    \lxs_if_split:VTF \l_lxs_input_product_tl
      { \exp_args:Nx \siunitx_quantity_product:nn { \seq_map_function:NN \l_lxs_in_seq \lxs_brace:n } {#2} }
      {
        \lxs_refused:nN {#1} \l__siunitx_quantity_number_tl
        \siunitx_unit_format:nN {#2} \l__siunitx_quantity_unit_tl
        \siunitx_quantity_print:VV \l__siunitx_quantity_number_tl \l__siunitx_quantity_unit_tl
      }
  }
\cs_new_protected:Npn \lxs_repeat:nn #1#2
  {
    \siunitx_number_parse:nN {#1} \l__siunitx_quantity_number_tl
    \use:c { __siunitx_quantity_parsed_ \l_siunitx_quantity_prefix_mode_tl :n } {#2}
    \exp_after:wN \lxs_repeat:nnnnnnnn \l__siunitx_quantity_number_tl {#2}
  }
\cs_new_protected:Npn \lxs_repeat:nnnnnnnn #1#2#3#4#5#6#7#8
  {
    \str_if_eq:eeTF { \tl_head:n {#5} } { S }
      { \lxs_math:n { \lxs_infix:nnnx { \lxs_pm: } { } { }
          { { \exp_not:N \siunitx_quantity_print:nV { \__siunitx_number_output:nnnnnnn {#1}{#2}{#3}{#4}{ }{#6}{#7}{ }
              } \exp_not:N \l__siunitx_quantity_unit_tl }
            { \exp_not:N \siunitx_quantity_print:nV { \exp_last_unbraced:Ne \lxs_split:w { \lxs_abs:on { \use_ii:nn #5
                } {#4} } .. \q_stop {#6}{#7} } \exp_not:N \l__siunitx_quantity_unit_tl } } } }
      { \siunitx_quantity_print:eV { \siunitx_number_output:N \l__siunitx_quantity_number_tl }
          \l__siunitx_quantity_unit_tl }
  }
\cs_new:Npn \lxs_split:w #1.#2.#3 \q_stop #4#5 { \__siunitx_number_output:nnnnnnn { }{ }{#1}{#2}{ }{#4}{#5}{ } }
\ExplSyntaxOff"#;
