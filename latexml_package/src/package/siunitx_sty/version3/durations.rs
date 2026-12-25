//! Durations (siunitx 3.5.0): hours, minutes and seconds are a sum of quantities whose ink has no sign.

/// Within `\duration`, `\__siunitx_duration_aux:` (siunitx.sty:8355), a component is a number with its value, and
/// `\__siunitx_sexagesimal_comp_print:nnn` (:8096) writes the sum; a negative one takes its later components away.
pub(super) const DURATIONS: &str = r#"\ExplSyntaxOn
\tl_new:N \l_lxs_sum_tl
\cs_new_eq:NN \lxs_duration_options: \__siunitx_duration_aux:
\cs_set_protected:Npn \__siunitx_duration_aux:
  {
    \lxs_duration_options:
    \cs_set:Npn \siunitx_number_output:NN ##1##2 { \siunitx_number_output:N ##1 }
    \cs_set_eq:NN \__siunitx_sexagesimal_comp_print:nnn \lxs_duration:nnn
  }
\cs_new_protected:Npn \lxs_duration:nnn #1#2#3
  {
    \tl_clear:N \l_lxs_sum_tl
    \lxs_duration_add:nN {#1} \l__siunitx_sexagesimal_unit_major_tl
    \lxs_duration_add:nN {#2} \l__siunitx_sexagesimal_unit_inter_tl
    \lxs_duration_add:nN {#3} \l__siunitx_sexagesimal_unit_minor_tl
    \exp_args:NV \lxs_math:n \l_lxs_sum_tl
  }
\cs_new_protected:Npn \lxs_duration_add:nN #1#2
  {
    \tl_if_blank:nF {#1}
      {
        \tl_if_empty:NTF \l_lxs_sum_tl
          { \tl_set:Nn \l_lxs_sum_tl { \lxs_component:nN {#1} #2 } }
          { \tl_set:Nx \l_lxs_sum_tl { \exp_not:N \lxs_infix:nnnn { \lxs_duration_sign: } { } { } { { \exp_not:V \l_lxs_sum_tl } { \exp_not:n { \lxs_component:nN {#1} #2 } } } } }
      }
  }
\cs_new_protected:Npn \lxs_component:nN #1#2
  {
    \group_begin:
      \exp_args:NV \siunitx_unit_options_apply:n #2
      \exp_args:NV \siunitx_unit_format:nN #2 \l__siunitx_quantity_unit_tl
      \siunitx_quantity_print:nV {#1} \l__siunitx_quantity_unit_tl
    \group_end:
  }
\cs_new_protected:Npn \lxs_duration_sign:
  {
    \str_if_eq:VnTF \l__siunitx_sexagesimal_sign_tl { - }
      { \lx@wrap [ role=ADDOP,meaning=minus ] { \text { \l__siunitx_sexagesimal_separator_tl } } }
      {
        \tl_if_empty:NTF \l__siunitx_sexagesimal_separator_tl { \lx@InvisiblePlus }
          { \lx@wrap [ role=ADDOP,meaning=plus ] { \text { \l__siunitx_sexagesimal_separator_tl } } }
      }
  }
\ExplSyntaxOff"#;
