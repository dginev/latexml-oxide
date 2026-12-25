//! siunitx 3.3 (TeX Live 2024) under the names of 3.4, each from its own code of that year.
use super::Renamed;

/// siunitx 3.3.12 has no `simplify-uncertainty` (3.4.0); its angle symbol over the decimal marker (siunitx.sty:3126,
/// :3197), its complex numbers, which parse in one step (:3271), and the angle it sets after a symbol (:3775).
pub(super) const RELEASE_3_3: [Renamed; 3] = [
  (
    r"\l__siunitx_number_uncert_mode_tl",
    r"\l__siunitx_number_uncert_simplify_bool",
    r#"\ExplSyntaxOn
\bool_new:N \l__siunitx_number_uncert_simplify_bool
\ExplSyntaxOff"#,
  ),
  (
    r"\__siunitx_angle_arc_print_auxvi:n",
    r"\__siunitx_angle_arc_print_auxvii:w",
    r#"\ExplSyntaxOn
\cs_set_protected:Npn \__siunitx_angle_arc_print_auxii:nw #1#2 \q_nil #3 \q_nil #4 \q_nil #5 \q_nil #6 \q_nil #7 \q_stop
  { \__siunitx_angle_arc_print_auxiv:nnnnn {#6} { } {#2#3#4} {#5} {#1} }
\cs_set_protected:Npn \__siunitx_angle_arc_print_auxvi:n { \__siunitx_angle_arc_print_auxix:n }
\ExplSyntaxOff"#,
  ),
  (
    r"\__siunitx_complex_parse:nNN",
    r"\__siunitx_complex_expand:n",
    r#"\ExplSyntaxOn
\cs_new_protected:Npn \__siunitx_complex_expand:n #1
  {
    \protected@edef \l__siunitx_complex_arg_tl {#1}
    \tl_set_eq:NN \l__siunitx_complex_input_tl \l__siunitx_complex_arg_tl
    \siunitx_number_normalize_symbols:N \l__siunitx_complex_arg_tl
  }
\cs_new_protected:Npn \__siunitx_complex_parse:V #1
  {
    \__siunitx_complex_parse_clear:
    \tl_if_empty:NF #1 { \__siunitx_complex_parse_comparator: }
    \__siunitx_complex_parse_check:
  }
\cs_set_protected:Npn \__siunitx_complex_parse:nNN #1#2#3
  { \__siunitx_complex_expand:n {#1} \__siunitx_complex_parse:V \l__siunitx_complex_arg_tl }
\tl_new:N \l__siunitx_complex_phase_tl
\tl_set:Nn \l__siunitx_complex_phase_tl { \lx@wrap [ role=MULOP ] { \l__siunitx_complex_symbol_angle_tl } }
\cs_new_protected:Npn \__siunitx_complex_format_phase:
  {
    \group_begin:
      \tl_clear:N \l__siunitx_complex_tmp_tl
      \tl_clear:N \l__siunitx_quantity_product_tl
      \bool_if:NT \l__siunitx_complex_polar_degree_bool
        { \siunitx_unit_format:VN \l__siunitx_complex_symbol_degree_tl \l__siunitx_complex_tmp_tl }
      \siunitx_quantity_print:VV \l__siunitx_complex_angle_tl \l__siunitx_complex_tmp_tl
    \group_end:
  }
\ExplSyntaxOff"#,
  ),
];
