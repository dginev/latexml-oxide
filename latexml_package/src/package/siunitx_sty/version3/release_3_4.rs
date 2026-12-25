//! siunitx 3.4 (TeX Live 2025 and 2026) under the names of 3.6 that the hooks use, each from its own code of that year.
use super::Renamed;

/// siunitx 3.4.14's modes of an uncertainty (siunitx.sty:2214), of its descriptors (:2213) and of a table's numbers
/// (:5992), its angles (:3216, :3260, :3336), which 3.5.0 made one kind of sexagesimal value, its table of prefixes
/// (:6648) and its parser of units (:6953), both public since 3.6.0.
pub(super) const RELEASE_3_4: [Renamed; 6] = [
  (
    r"\l__siunitx_number_uncert_desc_mode_tl",
    r"\l__siunitx_number_uncert_desc_mode_str",
    r#"\ExplSyntaxOn
\cs_new:Npn \l__siunitx_number_uncert_desc_mode_str { \l__siunitx_number_uncert_desc_mode_tl }
\ExplSyntaxOff"#,
  ),
  (
    r"\l__siunitx_table_align_mode_tl",
    r"\l__siunitx_table_align_mode_str",
    r#"\ExplSyntaxOn
\cs_new:Npn \l__siunitx_table_align_mode_str { \l__siunitx_table_align_mode_tl }
\ExplSyntaxOff"#,
  ),
  (
    r"\l__siunitx_number_uncert_mode_tl",
    r"\l__siunitx_number_uncert_mode_str",
    r#"\ExplSyntaxOn
\cs_new:Npn \l__siunitx_number_uncert_mode_str { \l__siunitx_number_uncert_mode_tl }
\ExplSyntaxOff"#,
  ),
  (
    r"\__siunitx_angle_arc_print:nnn",
    r"\__siunitx_sexagesimal_comp_print:nnn",
    r#"\ExplSyntaxOn
\tl_new:N \l__siunitx_sexagesimal_separator_tl
\cs_new_eq:NN \__siunitx_sexagesimal_comp_print:nnn \__siunitx_angle_arc_print:nnn
\cs_set_protected:Npn \__siunitx_angle_arc_print:nnn #1#2#3
  {
    \group_begin:
      \tl_set_eq:NN \l__siunitx_sexagesimal_separator_tl \l__siunitx_angle_separator_tl
      \tl_set:Nn \l__siunitx_angle_separator_tl { \l__siunitx_sexagesimal_separator_tl }
      \__siunitx_sexagesimal_comp_print:nnn {#1} {#2} {#3}
    \group_end:
  }
\cs_set_protected:Npn \__siunitx_angle_arc_print_auxiv:nnnnn { \__siunitx_sexagesimal_comp_print_auxiv:nnnnn }
\cs_set_protected:Npn \__siunitx_angle_arc_print_auxix:n { \__siunitx_sexagesimal_comp_print_auxix:nn { } }
\ExplSyntaxOff"#,
  ),
  (
    r"\l__siunitx_unit_prefixes_forward_prop",
    r"\l_siunitx_unit_prefix_to_power_prop",
    r#"\ExplSyntaxOn
\prop_new:N \l_siunitx_unit_prefix_to_power_prop
\prop_set_eq:NN \l_siunitx_unit_prefix_to_power_prop \l__siunitx_unit_prefixes_forward_prop
\cs_new_eq:NN \lxs_declare_prefix:Nnn \siunitx_declare_prefix:Nnn
\cs_set_protected:Npn \siunitx_declare_prefix:Nnn #1#2#3
  { \lxs_declare_prefix:Nnn #1 {#2} {#3} \prop_put:Nnn \l_siunitx_unit_prefix_to_power_prop {#3} {#2} }
\ExplSyntaxOff"#,
  ),
  (
    r"\__siunitx_unit_parse:n",
    r"\siunitx_unit_parse:nN",
    r#"\ExplSyntaxOn
\bool_new:N \l__siunitx_unit_setup_bool
\cs_new_protected:Npn \siunitx_unit_parse:nN #1#2
  {
    \__siunitx_unit_parse:n {#1}
    \prop_put:NnV \l__siunitx_unit_parsed_prop { total-units } \l__siunitx_unit_position_int
    \prop_set_eq:NN #2 \l__siunitx_unit_parsed_prop
  }
\ExplSyntaxOff"#,
  ),
];
