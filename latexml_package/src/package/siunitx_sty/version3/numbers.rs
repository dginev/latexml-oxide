//! Numbers. siunitx's parsed number is seven token lists, `{comparator}{sign}{integer}{decimal}{uncertainty}{exponent
//! sign}{exponent}` (siunitx.sty:2261); its own formatting functions print the pieces, and each piece states its value.

/// `\__siunitx_number_output:nnnnnnn` (siunitx.sty:2261).
pub(super) const NUMBERS: &str = r#"\ExplSyntaxOn
\bool_new:N \l_lxs_bracket_bool
\cs_new_eq:NN \lxs_out:nnnnnnnn \__siunitx_number_output:nnnnnnn
\cs_set:Npn \__siunitx_number_output:nnnnnnn #1#2#3#4#5#6#7#8
  {
    \tl_if_blank:nTF {#8}
      {
        \tl_if_blank:nTF {#1} { \use:n } { \exp_not:N \lx@wrap }
          { \exp_not:n {#1} \__siunitx_number_output_color:n {#2} \lxs_exp:nnnnnn {#2}{#3}{#4}{#5}{#6}{#7} }
      }
      { \lxs_out:nnnnnnnn {#1}{#2}{#3}{#4}{#5}{#6}{#7}{#8} }
  }
% siunitx's result for other packages, set in text or math (siunitx.sty:100)
\cs_new_eq:NN \lxs_number_format:nN \siunitx_number_format:nN
\cs_set_protected:Npn \siunitx_number_format:nN #1#2
  { \lxs_number_format:nN {#1} #2 \tl_if_empty:NF #2 { \tl_set:Nx #2 { \exp_not:N \ensuremath { \exp_not:V #2 } } } }
\prg_new_conditional:Npnn \lxs_exp:n #1 { p , T , TF }
  { \bool_lazy_and:nnTF { ! \tl_if_blank_p:n {#1} } { \bool_lazy_or_p:nn { \l__siunitx_number_zero_exponent_bool } { !
      \str_if_eq_p:nn {#1} { 0 } } } { \prg_return_true: } { \prg_return_false: } }
\cs_new:Npn \lxs_exp:nnnnnn #1#2#3#4#5#6
  {
    \lxs_exp:nTF {#6}
      {
        \tl_if_empty:NTF \l__siunitx_number_output_exp_marker_tl
          {
            \bool_lazy_or:nnTF { \tl_if_blank_p:n {#2} }
              { \bool_lazy_all_p:n { { ! \l__siunitx_number_unity_mantissa_bool } { \str_if_eq_p:nn { #2.#3 } { 1. } }
                  { \tl_if_blank_p:n {#4} } } }
              { \exp_not:N \lx@wrap { \tl_if_blank:nF {#1} { \exp_not:n {#1} } \lxs_pow:nn {#5}{#6} } }
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { \exp_not:V
                  \l__siunitx_number_exponent_product_tl } } { } { }
                  { { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ T } } { \lxs_pow:nn {#5}{#6} } } }
          }
          { \exp_not:N \lxs_num:nn { \lxs_mean:nnn {#1}{#2}{#3} \tl_if_blank:nF {#4} { ( \use_ii:nn #4 ) } E #5#6 }
              { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ } \__siunitx_number_output_exponent_auxiii:nnnnn {#5}{#6}{#2}{#3}{ }
                  } }
      }
      { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ } }
  }
\cs_new:Npn \lxs_pow:nn #1#2
  { \exp_not:N \lx@power { \exp_not:V \l__siunitx_number_exponent_base_tl } { \exp_not:N \lxs_num:nn { \str_if_eq:nnT
      {#1} { - } { - } #2 } { \__siunitx_number_output_exponent_auxiv:nnn { } {#1}{#2} } } }
% `E3` (siunitx.sty:2809): its sign and digits are one number
\cs_set:Npn \__siunitx_number_output_exponent_auxiii:nnnnn #1#2#3#4#5
  {
    \exp_not:V \l__siunitx_number_output_exp_marker_tl
    \exp_not:N \lx@wrap { \__siunitx_number_output_exponent_auxiv:nnn { } {#1} {#2} }
  }
\cs_new:Npn \lxs_mean:nnn #1#2#3
  { \exp_not:n {#1} \tl_if_blank:nTF { #2#3 } { 1 } {#2} \tl_if_blank:nF {#3} { . #3 } }
\cs_new:Npn \lxs_val:nnn #1#2#3
  { \exp_not:N \lxs_num:nn { \lxs_mean:nnn {#1}{#2}{#3} }
      { \__siunitx_number_output_sign:nnn { } {#1} { }
          \tl_if_blank:nTF { #2#3 } { \__siunitx_number_output_integer:nnn { } { } { 0 } }
            { \__siunitx_number_output_integer:nnn {#2}{#3}{ } }
          \__siunitx_number_output_decimal:nn {#3} { } \__siunitx_number_output_end: } }
\cs_new:Npn \lxs_mant:nnnnn #1#2#3#4#5
  {
    \tl_if_blank:nTF {#4} { \lxs_val:nnn {#1}{#2}{#3} }
      { \lxs_unc:nnennn {#5}{#3} { \int_compare:nNnTF { \tl_count:n {#4} } > 2 { M } { } } { \lxs_val:nnn {#1}{#2}{#3}
          } #4 { } \q_stop }
  }
% #1 T: an exponent follows, #2 the value's decimals, #3 M: several uncertainties, #4 what is built so far, #5 kinds left, #6 their data
\cs_new:Npn \lxs_unc:nnnnnn #1#2#3#4#5#6 \q_stop
  { \tl_if_blank:nTF {#5} {#4} { \exp_args:Nee \lxs_unc_next:nnnnnnn { \tl_head:n {#5} } { \tl_tail:n {#5} }
      {#1}{#2}{#3}{#4} #6 \q_stop } }
\cs_generate_variant:Nn \lxs_unc:nnnnnn { nnennn }
\cs_new:Npn \lxs_unc_next:nnnnnnn #1#2#3#4#5#6#7
  { \lxs_unc_go:nnnnnnw {#2}{#3}{#4}{#5} { \lxs_unc_one:nnnnnnn {#1}{#7}{#4}{#3}{#5}{#6}{#2} } }
\cs_new:Npn \lxs_unc_go:nnnnnnw #1#2#3#4#5#6 \q_stop { \lxs_unc:nnnnnn {#2}{#3}{#4}{#5}{#1} #6 \q_stop }
\cs_new:Npn \lxs_unc_one:nnnnnnn #1#2#3#4#5#6#7
  {
    \str_if_eq:nnTF {#1} { S }
      {
        \bool_lazy_or:nnTF { \str_if_eq_p:ee { \l__siunitx_number_uncert_mode_str } { separate } } { ! \tl_if_blank_p:n
            {#5} }
          {
            \bool_lazy_and:nnTF { \tl_if_blank_p:n {#7} } { \bool_lazy_or_p:nn { \l_lxs_bracket_bool } {
                \bool_lazy_and_p:nn { \l_siunitx_number_bracket_ambiguous_bool } { \str_if_eq_p:nn {#4} { T } } } }
              { \exp_not:N \lxs_infix:nnnn { \pm } { \exp_not:V \l__siunitx_number_bracket_open_tl } { \exp_not:V
                  \l__siunitx_number_bracket_close_tl } }
              { \exp_not:N \lxs_infix:nnnn { \pm } { } { } }
              { {#6} { \exp_not:N \lxs_num:nn { \lxs_abs:nn {#2}{#3} } { \__siunitx_number_output_uncert_augment:nnnn
                  {#2}{#3}{#2}{ } } } }
          }
          { \exp_not:N \lxs_compact:nn {#6} { \exp_not:N \lxs_num:nn { \lxs_abs:nn {#2}{#3} } {
              \__siunitx_number_output_uncert_S:nnnn {#3} { } {#1}{#2} } } }
      }
      { \exp_not:N \lxs_uncert:nnnn { uncertain } {#6} { { + \lxs_abs:on { \use_i:nn #2 } {#3} } { - \lxs_abs:on {
          \use_ii:nn #2 } {#3} } } { \lxs_asym:nnn #2 {#3} } }
  }
\cs_new_protected:Npn \lxs_mark: { }
\cs_new:Npn \lxs_asym:nnn #1#2#3 { \lxs_mark: { + \__siunitx_number_output_uncert_augment:nnnn {#1}{#3}{#1}{ } } { -
    \__siunitx_number_output_uncert_augment:nnnn {#2}{#3}{#2}{ } } }
\cs_new_protected:Npn \lxs_ink:nn #1#2 { \tl_if_head_eq_meaning:nNTF {#2} \lxs_mark: { \lxs_scripts:nNnn {#1} #2 } {
    #1 #2 } }
\cs_new_protected:Npn \lxs_scripts:nNnn #1#2#3#4 { \lx@subscript { \lx@superscript {#1} {#3} } {#4} }
% an uncertainty in the last digits as an absolute value: digits #1, decimals of the value #2
\cs_new:Npn \lxs_abs:nn #1#2 { \lxs_abs:en { \int_eval:n { \tl_count:n {#1} - \tl_count:n {#2} } } {#1} }
\cs_generate_variant:Nn \lxs_abs:nn { o }
\cs_new:Npn \lxs_abs_aux:nn #1#2
  { \int_compare:nNnTF {#1} > 0 { \tl_range:nnn {#2}{1}{#1} \int_compare:nNnF {#1} = { \tl_count:n {#2} } { .
      \tl_range:nnn {#2}{#1+1}{-1} } } { 0 . \prg_replicate:nn { \int_abs:n {#1} } { 0 } #2 } }
\cs_generate_variant:Nn \lxs_abs_aux:nn { e }
\cs_set_eq:NN \lxs_abs:en \lxs_abs_aux:en
\ExplSyntaxOff"#;
