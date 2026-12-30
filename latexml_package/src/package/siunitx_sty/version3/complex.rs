//! Complex numbers: one operand, its parsed real and imaginary parts each with their own uncertainty, or modulus and angle.

/// `\__siunitx_complex_format_cartesian_auxii:n` (siunitx.sty:3442), `\__siunitx_complex_format_polar:n` (:3628);
/// `\__siunitx_complex_parse_check:N` (:3099) and `\__siunitx_complex_parse_polar:nn` (:3296) tell a refused part.
pub(super) const COMPLEX: &str = r#"\ExplSyntaxOn
\cs_new:Npn \lxs_root: { \exp_not:N \lx@wrap [ role=ID,meaning=imaginary-unit ] { \exp_not:V \l__siunitx_complex_output_root_tl } }
\cs_set_protected:Npn \__siunitx_complex_format_cartesian_auxii:n #1
  {
    \__siunitx_complex_format_cartesian_units:n {#1}
    \tl_if_empty:NF \l__siunitx_complex_real_tl
      { \exp_after:wN \__siunitx_complex_drop_exponent:nnnnnnn \l__siunitx_complex_real_tl }
    \exp_after:wN \lxs_complex:nnnnnnnn \l__siunitx_complex_img_tl {#1}
  }
\tl_new:N \l_lxs_open_tl \tl_new:N \l_lxs_close_tl
\cs_new_protected:Npn \lxs_complex:nnnnnnnn #1#2#3#4#5#6#7#8
  {
    \bool_lazy_or:nnTF
      { \bool_lazy_and_p:nn { \l_siunitx_number_bracket_ambiguous_bool } { \lxs_exp_p:n {#7} } }
      { ! \bool_lazy_or_p:nn { \tl_if_blank_p:n {#8} } { \tl_if_empty_p:N \l__siunitx_complex_real_tl } }
      {
        \tl_set_eq:NN \l_lxs_open_tl \l__siunitx_complex_bracket_open_tl
        \tl_set_eq:NN \l_lxs_close_tl \l__siunitx_complex_bracket_close_tl
      }
      { \tl_clear:N \l_lxs_open_tl \tl_clear:N \l_lxs_close_tl }
    \tl_set:Nx \l__siunitx_complex_tmp_tl
      {
        \tl_if_empty:NTF \l__siunitx_complex_real_tl
          {
            \exp_not:N \lx@wrap
              {
                \exp_not:V \l_lxs_open_tl \exp_not:n {#1} \__siunitx_number_output_color:n {#2}
                \lxs_imag:nnnn {#2}{#3}{#4}{#5} \exp_not:V \l_lxs_close_tl
              }
          }
          {
            \exp_not:N \lxs_infix:nnnn { \tl_if_blank:nTF {#2} { + } { \__siunitx_number_output_color:n {#2} \exp_not:n {#2} } }
              { \exp_not:V \l_lxs_open_tl } { \exp_not:V \l_lxs_close_tl }
              {
                { \siunitx_number_output:N \l__siunitx_complex_real_tl }
                { \__siunitx_number_output_color:n {#2} \lxs_imag:nnnn { }{#3}{#4}{#5} }
              }
          }
      }
    \lxs_exp:nT {#7}
      {
        \tl_set:Nx \l__siunitx_complex_tmp_tl
          {
            \tl_if_empty:NTF \l__siunitx_number_output_exp_marker_tl
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { \exp_not:V \l__siunitx_number_exponent_product_tl } }
                  { } { } { { \exp_not:V \l__siunitx_complex_tmp_tl } { \lxs_pow:nn {#6}{#7} } } }
              { \exp_not:N \lxs_marked:nnn { \exp_not:V \l__siunitx_complex_tmp_tl } { \str_if_eq:nnT {#6} { - } { - } #7 }
                  { \__siunitx_number_output_exponent_auxiii:nnnnn {#6}{#7}{ }{ }{ } } }
          }
      }
  }
% `(1+2i)E3`: #1 the number, #2 the exponent, #3 the marker with it. The power of ten is content of the product's own dual:
% one of its own would merge into the marker's ink (compactXMDual), leaving a symbol named 10
\cs_new_protected:Npn \lxs_marked:nnn #1#2#3
  {
    \int_gincr:c { c@@lx@xmarg } \int_set_eq:Nc \l_lxs_a_int { c@@lx@xmarg } \int_gincr:c { c@@lx@xmarg }
    \use:x
      {
        \exp_not:N \lx@dual [ revert_as=presentation ]
          { \exp_not:N \lx@apply { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:N \l_lxs_a_int } } }
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } }
                \exp_not:N \lx@apply { \exp_not:N \lx@symbol [ meaning=power ] { } }
                  { \exp_not:N \lx@symbol [ role=NUMBER,meaning=10 ] { } \exp_not:N \lx@symbol [ role=NUMBER,meaning={#2} ] { } } } }
          { \exp_not:N \lx@wrap
              {
                \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {#1} }
                \exp_not:N \lx@xmarg { \int_use:N \l_lxs_a_int } { \exp_not:N \lx@InvisibleTimes }
                \exp_not:N \lx@wrap { \exp_not:n {#3} }
              } }
      }
  }
% sign, integer, decimals, uncertainty: the imaginary part with its root
\cs_new:Npn \lxs_imag:nnnn #1#2#3#4
  {
    \bool_lazy_all:nTF { { ! \l__siunitx_complex_print_unity_bool } { \str_if_eq_p:nn {#2.#3} { 1. } } { \tl_if_blank_p:n {#4} } }
      { \exp_not:n {#1} \lxs_root: }
      {
        \bool_if:NTF \l__siunitx_complex_root_after_bool
          { \exp_not:N \lxs_infix:nnnn { \lx@InvisibleTimes } { } { } { { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ } } { \lxs_root: } } }
          { \exp_not:n {#1} \exp_not:N \lxs_infix:nnnn { \lx@InvisibleTimes } { } { } { { \lxs_root: } { \lxs_mant:nnnnn { }{#2}{#3}{#4}{ } } } }
      }
  }
% `\angle` between the two parts is an operator without a meaning of its own
\cs_set_protected:Npn \__siunitx_complex_format_polar:n #1
  {
    \bool_if:NTF \l_siunitx_number_parse_bool
      {
        \tl_if_blank:nTF {#1}
          { \siunitx_number_process:NN \l__siunitx_complex_mag_tl \l__siunitx_complex_mag_tl }
          { \use:c { __siunitx_complex_format_polar_ \l_siunitx_quantity_prefix_mode_tl :n } {#1} }
        \tl_set:Nx \l__siunitx_complex_mag_tl { \siunitx_number_output:N \l__siunitx_complex_mag_tl }
      }
      { \tl_if_blank:nF {#1} { \siunitx_unit_format:nN {#1} \l__siunitx_complex_unit_tl } }
    \tl_if_eq:NnT \l__siunitx_complex_phase_tl { \ensuremath { \angle } }
      { \tl_set:Nn \l__siunitx_complex_phase_tl { \lx@wrap [ role=MULOP ] { \angle } } }
    \lxs_refused_complex:nnT {#1} \l__siunitx_complex_mag_tl
      {
        \lxs_math:n
          {
            \tl_if_blank:nTF {#1} { \lxs_polar: }
              { \lxs_infix:nnnn { \lxs_times:V \l__siunitx_quantity_product_tl } { } { } { { \lxs_polar: } { \siunitx_print_unit:V \l__siunitx_complex_unit_tl } } }
          }
      }
  }
\cs_new_protected:Npn \lxs_polar:
  {
    \int_gincr:c { c@@lx@xmarg } \int_set_eq:Nc \l_lxs_a_int { c@@lx@xmarg } \int_gincr:c { c@@lx@xmarg }
    \use:x
      {
        \exp_not:N \lx@dual [ revert_as=presentation ]
          { \exp_not:N \lx@apply { \exp_not:N \lx@symbol [ meaning=complex-polar ] { } }
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:N \l_lxs_a_int } }
                \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } } } }
          { \exp_not:N \lx@wrap
              {
                \exp_not:N \lx@xmarg { \int_use:N \l_lxs_a_int } { \exp_not:N \siunitx_print_number:V \exp_not:N \l__siunitx_complex_mag_tl }
                \exp_not:V \l__siunitx_complex_phase_tl { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:N \__siunitx_complex_format_phase: } }
              } }
      }
  }
% a part siunitx refuses (its Error): the whole prints as written
\bool_new:N \l_lxs_refused_bool
\cs_new_eq:NN \lxs_check:N \__siunitx_complex_parse_check:N
\cs_set_protected:Npn \__siunitx_complex_parse_check:N #1
  { \lxs_check:N #1 \tl_if_empty:NT #1 { \bool_set_true:N \l_lxs_refused_bool } }
\cs_new_protected:Npn \lxs_refused_complex:nnT #1#2#3
  {
    \bool_lazy_or:nnTF { \l_lxs_refused_bool } { \tl_if_empty_p:N #2 }
      {
        \tl_clear:N \l__siunitx_complex_unit_tl
        \tl_if_blank:nF {#1} { \siunitx_unit_format:nN {#1} \l__siunitx_complex_unit_tl }
        \siunitx_quantity_print:VV \l__siunitx_complex_input_tl \l__siunitx_complex_unit_tl
      }
      {#3}
  }
% (`{1.5}+{2.5}i`: siunitx's test for the end leaks a group's last tokens)
\cs_new_eq:NN \lxs_complex_split:nN \__siunitx_complex_parse_split:nN
\cs_set_protected:Npn \__siunitx_complex_parse_split:nN #1#2
  { \tl_if_single_token:nTF {#2} { \lxs_complex_split:nN {#1} #2 } { \__siunitx_complex_parse_split:nN {#1#2} } }
\cs_new_eq:NN \lxs_cartesian:n \__siunitx_complex_format_cartesian:n
\cs_set_protected:Npn \__siunitx_complex_format_cartesian:n #1
  { \lxs_refused_complex:nnT {#1} \c_space_tl { \lxs_cartesian:n {#1} } }
\cs_new_eq:NN \lxs_parse_polar:nn \__siunitx_complex_parse_polar:nn
\cs_set_protected:Npn \__siunitx_complex_parse_polar:nn #1#2
  {
    \lxs_parse_polar:nn {#1}{#2}
    \tl_set:Nn \l__siunitx_complex_input_tl { #1 : #2 }
    \bool_set:Nn \l_lxs_refused_bool { \tl_if_empty_p:N \l__siunitx_complex_mag_tl || \tl_if_empty_p:N \l__siunitx_complex_angle_tl }
  }
\ExplSyntaxOff"#;
