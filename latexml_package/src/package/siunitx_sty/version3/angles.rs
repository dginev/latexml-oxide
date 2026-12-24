//! Angles: degrees, minutes and seconds are one number, a sum whose ink has no sign.

/// `\__siunitx_angle_arc_print:nnn` (siunitx.sty:3216) and `\__siunitx_angle_arc_print_auxiv:nnnnn` (:3262).
pub(super) const ANGLES: &str = r#"\ExplSyntaxOn
\cs_new_eq:NN \lxs_arc:nnn \__siunitx_angle_arc_print:nnn
\cs_set_protected:Npn \__siunitx_angle_arc_print:nnn #1#2#3
  {
    \tl_clear:N \l_lxs_n_tl
    \tl_if_blank:nF {#1} { \tl_put_right:Nn \l_lxs_n_tl { #1 ° } }
    \tl_if_blank:nF {#2} { \tl_put_right:Nn \l_lxs_n_tl { #2 ′ } }
    \tl_if_blank:nF {#3} { \tl_put_right:Nn \l_lxs_n_tl { #3 ″ } }
    \tl_remove_all:Nn \l_lxs_n_tl { \q_nil }
    \tl_put_left:Nn \l__siunitx_angle_separator_tl { \lx@InvisiblePlus }
    \lxs_math:n { \exp_args:NV \lxs_num:nn \l_lxs_n_tl { \lxs_arc:nnn {#1} {#2} {#3} } }
  }
\cs_generate_variant:Nn \__siunitx_angle_arc_print:nnn { VVV }
% `angle-symbol-over-decimal`: the symbol stands before the decimals, not over their marker
\cs_set_protected:Npn \__siunitx_angle_arc_print_auxiv:nnnnn #1#2#3#4#5
  {
    \siunitx_print_number:n {#3}
    \tl_if_blank:nF {#1} { \siunitx_print_number:n {#4} }
    \__siunitx_angle_arc_print_auxix:n {#5}
    \siunitx_print_number:n {#1#2}
  }
\ExplSyntaxOff"#;
