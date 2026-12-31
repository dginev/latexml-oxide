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
        \bool_lazy_and:nnTF { \str_if_eq_p:nn {#2} { - } } { ! \tl_if_empty_p:N \l__siunitx_number_negative_color_tl }
          { \lxs_braced:n } { \use:n }
          {
            \tl_if_blank:nTF {#1} { \use:n } { \exp_not:N \lx@wrap }
              { \exp_not:n {#1} \__siunitx_number_output_color:n {#2}
                  \bool_lazy_and:nnTF { \tl_if_blank_p:n {#7} } { \l__siunitx_number_zero_exponent_bool }
                    { \lxs_exp:nnnnnn {#2}{#3}{#4}{#5}{ }{ 0 } } { \lxs_exp:nnnnnn {#2}{#3}{#4}{#5}{#6}{#7} } }
          }
      }
      { \lxs_out:nnnnnnnn {#1}{#2}{#3}{#4}{#5}{#6}{#7}{#8} }
  }
\cs_new:Npn \lxs_braced:n #1 { {#1} }
% siunitx's result for other packages, set in text or math (siunitx.sty:100)
\cs_new_eq:NN \lxs_number_format:nN \siunitx_number_format:nN
\cs_set_protected:Npn \siunitx_number_format:nN #1#2
  { \lxs_number_format:nN {#1} #2 \tl_if_empty:NF #2 { \tl_set:Nx #2 { \exp_not:N \ensuremath { \exp_not:V #2 } } } }
\prg_new_conditional:Npnn \lxs_exp:n #1 { p , T , TF }
  { \bool_lazy_and:nnTF { ! \tl_if_blank_p:n {#1} } { \bool_lazy_or_p:nn { \l__siunitx_number_zero_exponent_bool } { !
      \str_if_eq_p:nn {#1} { 0 } } } { \prg_return_true: } { \prg_return_false: } }
% `e3`, `1e3` with `print-unity-mantissa = false`: the power stands alone
\prg_new_conditional:Npnn \lxs_no_mantissa:nnn #1#2#3 { TF }
  { \bool_lazy_or:nnTF { \tl_if_blank_p:n {#1} } { \bool_lazy_all_p:n { { ! \l__siunitx_number_unity_mantissa_bool } {
      \str_if_eq_p:nn { #1.#2 } { 1. } } { \tl_if_blank_p:n {#3} } } } { \prg_return_true: } { \prg_return_false: } }
\cs_new:Npn \lxs_exp:nnnnnn #1#2#3#4#5#6
  {
    \lxs_exp:nTF {#6}
      {
        \tl_if_empty:NTF \l__siunitx_number_output_exp_marker_tl
          {
            \lxs_no_mantissa:nnnTF {#2}{#3}{#4}
              { \exp_not:N \lx@wrap { \tl_if_blank:nF {#1} { \exp_not:n {#1} } \lxs_pow:nn {#5}{#6} } }
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { \exp_not:V
                  \l__siunitx_number_exponent_product_tl } } { } { }
                  { { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ T } } { \lxs_pow:nn {#5}{#6} } } }
          }
          { \exp_not:N \lxs_num:nn { \lxs_mean:nnn {#1}{#2}{#3} \tl_if_blank:nF {#4} { ( \use_ii:nn #4 ) } E #5#6 }
              {
                \lxs_no_mantissa:nnnTF {#2}{#3}{#4}
                  { \exp_not:n {#1} \__siunitx_number_output_exponent_auxiii:nnnnn {#5}{#6}{#2}{#3}{ } }
                  { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { } } { } { }
                      { { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ } } { \__siunitx_number_output_exponent_auxiii:nnnnn {#5}{#6}{#2}{#3}{ } } } }
              }
          }
      }
      { \lxs_mant:nnnnn {#1}{#2}{#3}{#4}{ } }
  }
\cs_new:Npn \lxs_pow:nn #1#2
  { \exp_not:N \lx@power { \exp_not:V \l__siunitx_number_exponent_base_tl } { \exp_not:N \lxs_num:nn { \str_if_eq:nnT
      {#1} { - } { - } #2 } { \__siunitx_number_output_exponent_auxiv:nnn { } {#1}{#2} } } }
% `1.71E-8` (siunitx.sty:2809) is the mantissa times a power: the marker means 10, an invisible `power` stands between it
% and the exponent, an invisible `times` before it (Perl siunitx.sty.ltxml:589-597)
\cs_set:Npn \__siunitx_number_output_exponent_auxiii:nnnnn #1#2#3#4#5
  {
    \exp_not:N \lx@apply { \exp_not:c { lx@six@InvisiblePower } }
      {
        \exp_not:N \lx@wrap [ meaning=10 ] { \exp_not:V \l__siunitx_number_output_exp_marker_tl }
        \exp_not:N \lx@wrap [ role=NUMBER ] { \__siunitx_number_output_exponent_auxiv:nnn { } {#1} {#2} }
      }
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
      { \lxs_unc:nnennn {#5}{#3} { \int_compare:nNnT { \tl_count:n {#4} } > 2 { \int_eval:n { \tl_count:n {#4} - 1 } } }
          { \lxs_val:nnn {#1}{#2}{#3} } #4 { } \q_stop }
  }
% #1 T: an exponent follows, #2 the value's decimals, #3 how many uncertainties where there are several, #4 what is built so
% far, #5 kinds left, #6 their data
\cs_new:Npn \lxs_unc:nnnnnn #1#2#3#4#5#6 \q_stop
  { \tl_if_blank:nTF {#5} {#4} { \exp_args:Nee \lxs_unc_next:nnnnnnn { \tl_head:n {#5} } { \tl_tail:n {#5} }
      {#1}{#2}{#3}{#4} #6 \q_stop } }
\cs_generate_variant:Nn \lxs_unc:nnnnnn { nnennn }
\cs_new:Npn \lxs_unc_next:nnnnnnn #1#2#3#4#5#6#7
  { \lxs_unc_go:nnnnnnw {#2}{#3}{#4}{#5} { \lxs_unc_one:nnnnnnn {#1}{#7}{#4}{#3}{#5}{#6}{#2} } }
\cs_new:Npn \lxs_unc_go:nnnnnnw #1#2#3#4#5#6 \q_stop { \lxs_unc:nnnnnn {#2}{#3}{#4}{#5}{#1} #6 \q_stop }
\cs_new:Npn \lxs_unc_one:nnnnnnn #1#2#3#4#5#6#7
  {
    \bool_lazy_all:nTF { { \str_if_eq_p:nn {#1} { A } } { \l__siunitx_number_uncert_simplify_bool }
        { \str_if_eq_p:ee { \use_i:nn #2 } { \use_ii:nn #2 } } }
      { \exp_args:Nne \lxs_unc_kind:nnnnnnn { S } { \use_i:nn #2 } {#3}{#4} { \tl_if_blank:nTF {#5} { 0 } {#5} } }
      { \lxs_unc_kind:nnnnnnn {#1}{#2}{#3}{#4}{#5} }
    {#6}{#7}
  }
\cs_new:Npn \lxs_unc_kind:nnnnnnn #1#2#3#4#5#6#7
  {
    \str_if_eq:nnTF {#1} { S }
      {
        \bool_lazy_or:nnTF { \str_if_eq_p:ee { \l__siunitx_number_uncert_mode_str } { separate } } { ! \tl_if_blank_p:n
            {#5} }
          {
            \bool_lazy_and:nnTF { \tl_if_blank_p:n {#7} } { \bool_lazy_or_p:nn { \l_lxs_bracket_bool } {
                \bool_lazy_and_p:nn { \l_siunitx_number_bracket_ambiguous_bool } { \str_if_eq_p:nn {#4} { T } } } }
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_pm: } { \exp_not:V \l__siunitx_number_bracket_open_tl } { \exp_not:V
                  \l__siunitx_number_bracket_close_tl } }
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_pm: } { } { } }
              { {#6} { \lxs_described:nnn {#5}{#7} { \exp_not:N \lxs_num:nn { \lxs_abs:nn {#2}{#3} } {
                  \__siunitx_number_output_uncert_augment:nnnn {#2}{#3}{#2}{ } } } } }
          }
          { \exp_not:N \lxs_compact:nn {#6} { \exp_not:N \lxs_num:nn { \lxs_abs:nn {#2}{#3} } {
              \__siunitx_number_output_uncert_S:nnnn {#3} { } {#1}{#2} } } }
      }
      { \lxs_described:nnn {#5}{#7} { \exp_not:N \lxs_uncert:nnnn { uncertain } {#6} { { + \lxs_abs:on { \use_i:nn #2 } {#3} }
          { - \lxs_abs:on { \use_ii:nn #2 } {#3} } } { \lxs_asym:nnn #2 {#3} } } }
  }
% `uncertainty-descriptors = {sys, stat}`, one for each of several uncertainties (siunitx.sty:2606-2646): #1 how many there
% are, #2 the kinds after this one, #3 the uncertainty
\cs_new:Npn \lxs_described:nnn #1#2#3
  {
    \tl_if_blank:nTF {#1} {#3}
      { \lxs_described:en { \clist_item:Nn \l__siunitx_number_uncert_desc_clist { #1 - \tl_count:n {#2} } } {#3} }
  }
\cs_new:Npn \lxs_described:nn #1#2
  {
    \tl_if_blank:nTF {#1} {#2}
      {
        \exp_not:N \lxs_annotated:nnnn { \str_if_eq:eeT { \l__siunitx_number_uncert_desc_mode_str } { subscript } { T } }
          {#2} {#1}
          {
            \str_if_eq:eeTF { \l__siunitx_number_uncert_desc_mode_str } { subscript } { \exp_not:V \l_siunitx_unit_font_tl {#1} }
              { \use:c { __siunitx_number_output_uncert_desc_ \l__siunitx_number_uncert_desc_mode_str :n } {#1} }
          }
      }
  }
\cs_generate_variant:Nn \lxs_described:nn { e }
\cs_new_protected:Npn \lxs_mark: { }
% a value and its uncertainty are `uncertain`, with ± or brackets (Perl siunitx.sty.ltxml:538, 548)
\cs_new_protected:Npn \lxs_pm: { \lx@wrap [ role=ADDOP,meaning=uncertain ] { \pm } }
\cs_new:Npn \lxs_asym:nnn #1#2#3 { \lxs_mark: { + \__siunitx_number_output_uncert_augment:nnnn {#1}{#3}{#1}{ } } { -
    \__siunitx_number_output_uncert_augment:nnnn {#2}{#3}{#2}{ } } }
\cs_new_protected:Npn \lxs_ink:nn #1#2 { \tl_if_head_eq_meaning:nNTF {#2} \lxs_mark: { \lxs_scripts:nNnn {#1} #2 } {
    #1 #2 } }
\use:x
  {
    \cs_new_protected:Npn \exp_not:N \lxs_scripts:nNnn ##1##2##3##4
      { ##1 \char_generate:nn { `\^ } { 7 } {##3} \char_generate:nn { `\_ } { 8 } {##4} }
  }
% an uncertainty in the last digits as an absolute value: digits #1, decimals of the value #2
\cs_new:Npn \lxs_abs:nn #1#2 { \lxs_abs:en { \int_eval:n { \tl_count:n {#1} - \tl_count:n {#2} } } {#1} }
\cs_generate_variant:Nn \lxs_abs:nn { o }
\cs_new:Npn \lxs_abs_aux:nn #1#2
  { \int_compare:nNnTF {#1} > 0 { \tl_range:nnn {#2}{1}{#1} \int_compare:nNnF {#1} = { \tl_count:n {#2} } { .
      \tl_range:nnn {#2}{#1+1}{-1} } } { 0 . \prg_replicate:nn { \int_abs:n {#1} } { 0 } #2 } }
\cs_generate_variant:Nn \lxs_abs_aux:nn { e }
\cs_set_eq:NN \lxs_abs:en \lxs_abs_aux:en
\ExplSyntaxOff"#;
