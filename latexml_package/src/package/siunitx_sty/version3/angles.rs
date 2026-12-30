//! Angles: degrees, minutes and seconds are one number, a sum whose ink has no sign.

/// `\__siunitx_sexagesimal_comp_print:nnn` (siunitx.sty:8096), `…_auxix:nn` (:8207), a component and its unit, and
/// `…_auxiv:nnnnn` (:8134), its symbol over the decimal marker.
pub(super) const ANGLES: &str = r#"\ExplSyntaxOn
\cs_new_eq:NN \lxs_arc:nnn \__siunitx_sexagesimal_comp_print:nnn
\cs_set_protected:Npn \__siunitx_sexagesimal_comp_print:nnn #1#2#3
  {
    \tl_clear:N \l_lxs_n_tl
    \lxs_arc_part:nn {#1} { ° } \lxs_arc_part:nn {#2} { ′ } \lxs_arc_part:nn {#3} { ″ }
    \tl_put_left:Nn \l__siunitx_sexagesimal_separator_tl { \lx@InvisiblePlus }
    \lxs_math:n { \exp_args:NV \lxs_num:nn \l_lxs_n_tl { \lxs_arc:nnn {#1} {#2} {#3} } }
  }
% #1 as siunitx prints it, comparator, sign, integer, marker, decimals and the rest between quarks (siunitx.sty:2261)
\cs_new_protected:Npn \lxs_arc_part:nn #1#2
  { \tl_if_blank:nF {#1} { \lxs_arc_value:w #1 \q_nil \q_nil \q_nil \q_nil \q_nil \q_stop \tl_put_right:Nn \l_lxs_n_tl {#2} } }
\cs_new_protected:Npn \lxs_arc_value:w #1 \q_nil #2 \q_nil #3 \q_nil #4 \q_nil #5 \q_nil #6 \q_stop
  {
    \tl_put_right:Nn \l_lxs_n_tl {#1#2} \lxs_arc_digits:n {#3}
    \tl_if_blank:nF {#4} { \tl_put_right:Nn \l_lxs_n_tl { . } } \lxs_arc_digits:n {#5}
    \tl_put_right:Nn \l_lxs_n_tl {#6} \tl_remove_all:Nn \l_lxs_n_tl { \q_nil }
  }
% #1, digits and perhaps an uncertainty (`45(2)`), without the separator of the digit groups (siunitx.sty:2438), compared as
% strings: it may hold braces, `\text{\,}` or `{,}` (1709.05016)
\cs_new_protected:Npn \lxs_arc_digits:n #1
  {
    \tl_set:Nn \l_lxs_arc_tl {#1}
    \tl_if_empty:NF \l__siunitx_number_group_separator_tl
      {
        \str_if_eq:VnTF \l__siunitx_number_group_separator_tl { , }
          { \str_set:Nn \l_lxs_arc_separator_str { \mathord { , } } }
          { \str_set:NV \l_lxs_arc_separator_str \l__siunitx_number_group_separator_tl }
        \exp_args:NNV \str_if_in:NnT \l_lxs_arc_tl \l_lxs_arc_separator_str
          { \str_set:Nn \l_lxs_arc_tl {#1} \exp_args:NNV \str_remove_all:Nn \l_lxs_arc_tl \l_lxs_arc_separator_str }
      }
    \tl_put_right:NV \l_lxs_n_tl \l_lxs_arc_tl
  }
\tl_new:N \l_lxs_arc_tl \str_new:N \l_lxs_arc_separator_str
\cs_set_protected:Npn \__siunitx_sexagesimal_comp_print_auxix:nn #1#2
  {
    \tl_if_blank:nF {#1} { \siunitx_print_number:n {#1} }
    \group_begin:
      \bool_set_true:N \l_lxs_arc_bool
      \siunitx_unit_options_apply:n {#2}
      \siunitx_unit_format:nN {#2} \l_lxs_n_tl
      \siunitx_print_unit:V \l_lxs_n_tl
    \group_end:
  }
% `angle-symbol-over-decimal`: the symbol stands before the decimals, not over their marker
\cs_set_protected:Npn \__siunitx_sexagesimal_comp_print_auxiv:nnnnn #1#2#3#4#5
  {
    \siunitx_print_number:n {#3}
    \tl_if_blank:nF {#1} { \siunitx_print_number:n {#4} }
    \__siunitx_sexagesimal_comp_print_auxix:nn { } {#5}
    \siunitx_print_number:n {#1#2}
  }
\ExplSyntaxOff"#;
