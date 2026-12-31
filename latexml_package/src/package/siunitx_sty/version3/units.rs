//! Units. While siunitx formats a parsed unit (siunitx.sty:6858-7378) each part keeps the names it was written with, and
//! is one `\lx@unit`: `\kilo\metre` is a `kilometer`, `\kilogram\of{metal}` a `kilogram-metal`.

/// `\__siunitx_unit_parse_prefix:Nn` (siunitx.sty:6668), `…_qualifier:nn` (:6697), `…_unit:Nn` (:6717);
/// `…_format:nNN` (:6431), `…_parsed:` (:6858), `…_parsed:n` (:6883), `…_power_superscript:` (:7092), `…_superscipt:w` (:7109),
/// `…_special:` (:7233), `…_unit:` (:7247), `…_output:` (:7252), `…_output_aux:nn` (:7297), `…_finalise:` (:7320).
pub(super) const UNITS: &str = r#"\ExplSyntaxOn
\seq_new:N \l_lxs_num_seq \seq_new:N \l_lxs_den_seq \tl_new:N \l_lxs_n_tl \bool_new:N
    \l_lxs_done_bool
\prop_const_from_keyval:Nn \c_lxs_alias_prop { metre=meter }
% the names stand with the parsed unit, which siunitx hands from the parser to the formatter
\cs_new_protected:Npn \lxs_name:nn #1#2
  { \prop_put:Nxx \l__siunitx_unit_parsed_prop { name- #1 - \int_use:N \l__siunitx_unit_position_int } {#2} }
\cs_new:Npn \lxs_alias:n #1 { \prop_if_in:NnTF \c_lxs_alias_prop {#1} { \prop_item:Nn \c_lxs_alias_prop {#1} } {#1} }
\cs_generate_variant:Nn \lxs_alias:n { e }
\cs_generate_variant:Nn \prop_put:Nnn { Nxx }
\cs_if_exist:NF \prop_item:Ne { \cs_generate_variant:Nn \prop_item:Nn { Ne } }
\cs_new_eq:NN \lxs_parse_unit:Nn \__siunitx_unit_parse_unit:Nn
\cs_set_protected:Npn \__siunitx_unit_parse_unit:Nn #1#2 { \lxs_parse_unit:Nn {#1}{#2} \lxs_name:nn { unit } {
    \lxs_alias:e { \cs_to_str:N #1 } } }
\cs_new_eq:NN \lxs_parse_prefix:Nn \__siunitx_unit_parse_prefix:Nn
\cs_set_protected:Npn \__siunitx_unit_parse_prefix:Nn #1#2 { \lxs_parse_prefix:Nn {#1}{#2} \int_incr:N
    \l__siunitx_unit_position_int \lxs_name:nn { prefix } { \lxs_alias:e { \cs_to_str:N #1 } } \lxs_name:nn
    { ink-prefix } { \exp_not:n {#2} } \int_decr:N
    \l__siunitx_unit_position_int }
\cs_new_eq:NN \lxs_parse_qualifier:nn \__siunitx_unit_parse_qualifier:nn
\cs_set_protected:Npn \__siunitx_unit_parse_qualifier:nn #1#2 { \lxs_parse_qualifier:nn {#1}{#2} \lxs_name:nn { qual }
    { - \int_compare:nNnTF { \tl_count:n {#1} } = 1 { \cs_to_str:N #1 } { \tl_to_str:n {#2} } } }
% `prefix-mode = combine-exponent` changes the parsed prefix (siunitx.sty:6958), `extract-exponent` prints none, or the kilo
% of a mass (:7146-7178): the name follows
\prop_const_from_keyval:Nn \c_lxs_prefix_prop
  {
    -30 = quecto , -27 = ronto , -24 = yocto , -21 = zepto , -18 = atto , -15 = femto , -12 = pico , -9 = nano ,
    -6 = micro , -3 = milli , -2 = centi , -1 = deci , 1 = deca , 2 = hecto , 3 = kilo , 6 = mega , 9 = giga ,
    12 = tera , 15 = peta , 18 = exa , 21 = zetta , 24 = yotta , 27 = ronna , 30 = quetta
  }
\tl_new:N \l_lxs_ink_tl
\cs_new_protected:Npn \lxs_prefix_name:
  {
    \tl_set:Nx \l_lxs_n_tl { prefix - \int_use:N \l__siunitx_unit_position_int }
    \prop_get:NVNF \l__siunitx_unit_parsed_prop \l_lxs_n_tl \l_lxs_ink_tl { \tl_clear:N \l_lxs_ink_tl }
    \str_if_eq:eeF { \exp_not:V \l_lxs_ink_tl } { \prop_item:Ne \l__siunitx_unit_parsed_prop { name-ink- \l_lxs_n_tl } }
      {
        \prop_get:NVNTF \l_siunitx_unit_prefix_to_power_prop \l_lxs_ink_tl \l_tmpa_tl
          { \prop_put:Nxx \l__siunitx_unit_parsed_prop { name- \l_lxs_n_tl } { \prop_item:Ne \c_lxs_prefix_prop { \l_tmpa_tl } } }
          { \tl_if_empty:NT \l_lxs_ink_tl { \prop_put:Nxx \l__siunitx_unit_parsed_prop { name- \l_lxs_n_tl } { } } }
      }
    \bool_lazy_and:nnT { \l__siunitx_unit_prefix_exp_bool }
      { \prop_if_in_p:NV \l_siunitx_unit_prefix_to_power_prop \l_lxs_ink_tl }
      {
        \prop_put:Nxx \l__siunitx_unit_parsed_prop { name- \l_lxs_n_tl }
          {
            \bool_lazy_and:nnT { \l__siunitx_unit_mass_kilogram_bool }
              { \exp_args:NNe \prop_if_in_p:Nn \l__siunitx_unit_parsed_prop
                  { command- \int_use:N \l__siunitx_unit_position_int } }
              { kilo }
          }
      }
  }
\cs_new_protected:Npn \lxs_wrap_unit:
  {
    \bool_if:NF \l_lxs_done_bool
      {
        \__siunitx_unit_format_font:
        \lxs_prefix_name:
        \tl_set:Nx \l__siunitx_unit_current_tl
          { \exp_not:N \lx@unit { \lxs_arc: \clist_map_function:nN { prefix , unit , qual } \lxs_get:n } { \exp_not:V
              \l__siunitx_unit_current_tl } }
        \bool_set_true:N \l_lxs_done_bool
      }
  }
% the degree of an angle is an `arcdegree` (Perl siunitx.sty.ltxml:137), the unit `\degree` a `degree`
\bool_new:N \l_lxs_arc_bool
\cs_new:Npn \lxs_arc: { \bool_if:NT \l_lxs_arc_bool { \str_if_eq:eeT { \lxs_get:n { unit } } { degree } { arc } } }
\cs_new:Npn \lxs_get:n #1 { \prop_item:Ne \l__siunitx_unit_parsed_prop { name- #1 - \int_use:N \l__siunitx_unit_position_int } }
\cs_new_eq:NN \lxs_format_unit: \__siunitx_unit_format_unit:
\cs_set_protected:Npn \__siunitx_unit_format_unit: { \bool_set_false:N \l_lxs_done_bool \lxs_format_unit: }
\cs_new_eq:NN \lxs_sup: \__siunitx_unit_format_power_superscript:
\cs_set_protected:Npn \__siunitx_unit_format_power_superscript: { \lxs_wrap_unit: \lxs_sup: }
\cs_set_protected:Npn \__siunitx_unit_format_power_superscipt:w #1 . #2 . #3 \q_stop
  {
    \tl_set:Nx \l__siunitx_unit_current_tl
      { \exp_not:N \lx@power { \__siunitx_unit_format_bracket:N \l__siunitx_unit_current_tl } { \exp_not:n {#1}
          \tl_if_blank:nF {#2} { \exp_not:V \l_siunitx_number_output_decimal_tl #2 } } }
    \bool_set_true:N \l__siunitx_unit_current_script_bool \bool_set_false:N \l__siunitx_unit_bracket_bool
  }
\cs_new_eq:NN \lxs_special: \__siunitx_unit_format_special:
\cs_set_protected:Npn \__siunitx_unit_format_special: { \lxs_wrap_unit: \lxs_special: }
\cs_new_eq:NN \lxs_output: \__siunitx_unit_format_output:
\cs_set_protected:Npn \__siunitx_unit_format_output: { \lxs_wrap_unit: \lxs_output: }
\cs_new_eq:NN \lxs_format_parsed:n \__siunitx_unit_format_parsed:n
\cs_set_protected:Npn \__siunitx_unit_format_parsed:n #1 { \seq_clear:N \l_lxs_num_seq \seq_clear:N \l_lxs_den_seq
    \lxs_format_parsed:n {#1} }
\cs_set_protected:Npn \__siunitx_unit_format_output_aux:nn #1#2
  {
    \str_if_eq:nnTF {#1} { denominator }
      { \seq_put_right:NV \l_lxs_den_seq \l__siunitx_unit_current_tl \tl_set:Nn \l__siunitx_unit_denominator_tl { x } }
      {
        \bool_lazy_and:nnTF { \l__siunitx_unit_per_symbol_bool } { ! \l__siunitx_unit_numerator_bool }
          {
            \tl_set:Nx \l_lxs_n_tl
              { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_divide:n { \exp_not:V \l__siunitx_unit_per_symbol_tl } }
                  { } { }
                  { { \seq_if_empty:NTF \l_lxs_num_seq { 1 } { \lxs_prod:Nnn \l_lxs_num_seq { } { } } } { \exp_not:V
                      \l__siunitx_unit_current_tl } } }
            \seq_clear:N \l_lxs_num_seq \seq_put_right:NV \l_lxs_num_seq \l_lxs_n_tl
          }
          { \seq_put_right:NV \l_lxs_num_seq \l__siunitx_unit_current_tl }
        \tl_set:Nn \l__siunitx_unit_formatted_tl { x }
      }
  }
\cs_generate_variant:Nn \__siunitx_unit_format_output_aux:nn { nV , nv }
\cs_new:Npn \lxs_brace:n #1 { { \exp_not:n {#1} } }
\cs_new:Npn \lxs_prod:Nnn #1#2#3
  { \int_compare:nNnTF { \seq_count:N #1 } = 1 { #2 \seq_item:Nn #1 { 1 } #3 }
      { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { \exp_not:V \l__siunitx_unit_product_tl } } {#2} {#3} {
          \seq_map_function:NN #1 \lxs_brace:n } } }
\cs_new_protected:Npn \lxs_ratio:nnn #1#2#3 { \lxs_infix:nnnn {#2} { } { } { {#1}{#3} } }
\cs_new_protected:Npn \lxs_over:nNnn #1#2 { \lxs_ratio:nnn {#1} }
\cs_new_protected:Npn \lxs_recip:nn { \lxs_ratio:nnn { 1 } }
\cs_new:Npn \lxs_one: { \seq_if_empty:NTF \l_lxs_num_seq { 1 } { \lxs_prod:Nnn \l_lxs_num_seq { } { } } }
\cs_set_protected:Npn \__siunitx_unit_format_finalise:
  {
    \tl_set:Nx \l__siunitx_unit_formatted_tl
      {
        \seq_if_empty:NTF \l_lxs_den_seq { \lxs_prod:Nnn \l_lxs_num_seq { } { } }
          {
            \bool_if:NTF \l__siunitx_unit_powers_positive_bool
              {
                \bool_if:NTF \l__siunitx_unit_per_symbol_bool
                  { \seq_if_empty:NTF \l_lxs_num_seq { \exp_not:N \lxs_recip:nn } { \exp_not:N \lxs_ratio:nnn {
                      \lxs_one: } }
                      { \exp_not:N \lxs_divide:n { \exp_not:V \l__siunitx_unit_per_symbol_tl } }
                        { \bool_lazy_and:nnTF { \l__siunitx_unit_denominator_bracket_bool } { \int_compare_p:nNn {
                            \seq_count:N \l_lxs_den_seq } > 1 }
                            { \lxs_prod:Nnn \l_lxs_den_seq { \exp_not:V \l__siunitx_unit_bracket_open_tl } {
                                \exp_not:V \l__siunitx_unit_bracket_close_tl } }
                            { \lxs_prod:Nnn \l_lxs_den_seq { } { } } } }
                  { \exp_not:V \l_siunitx_unit_fraction_tl { \lxs_one: } { \lxs_prod:Nnn \l_lxs_den_seq { } { } } }
              }
              { \lxs_both: }
          }
      }
  }
% display and inline forms are given apart only where they differ
\cs_new_eq:NN \lxs_format_parsed: \__siunitx_unit_format_parsed:
\cs_set_protected:Npn \__siunitx_unit_format_parsed:
  {
    \lxs_format_parsed:
    \exp_args:NV \tl_if_head_eq_meaning:nNT \l__siunitx_unit_formatted_tl \mathchoice
      { \exp_after:wN \lxs_choice:Nnnnn \l__siunitx_unit_formatted_tl }
  }
\cs_new_protected:Npn \lxs_choice:Nnnnn #1#2#3#4#5
  { \tl_if_eq:nnT {#2} {#3} { \tl_set:Nn \l__siunitx_unit_formatted_tl {#2} } }
\cs_new:Npn \lxs_both:
  { \int_compare:nNnTF { \seq_count:N \l_lxs_num_seq + \seq_count:N \l_lxs_den_seq } = 1 { \seq_item:Nn \l_lxs_den_seq
      { 1 } }
      { \exp_not:N \lxs_infix:nnnn { \exp_not:N \lxs_times:n { \exp_not:V \l__siunitx_unit_product_tl } } { } { } {
          \seq_map_function:NN \l_lxs_num_seq \lxs_brace:n \seq_map_function:NN \l_lxs_den_seq \lxs_brace:n } } }
% siunitx.sty:6431 with its loop over the 215 units in Rust
\cs_set_protected:Npn \__siunitx_unit_format:nNN #1#2#3
  {
    \group_begin:
      \lx@six@activate@units {#1}
      \siunitx_unit_options_apply:n {#1}
      \bool_set_true:N \l__siunitx_unit_setup_bool
      \tl_clear:N \l__siunitx_unit_formatted_tl
      \fp_zero:N \l__siunitx_unit_prefix_fp
      \bool_if:NTF \l__siunitx_unit_parse_bool
        {
          \__siunitx_unit_if_symbolic:nTF {#1}
            {
              \siunitx_unit_parse:nN {#1} \l__siunitx_unit_parsed_prop
              \int_set:Nn \l__siunitx_unit_position_int { \prop_item:Nn \l__siunitx_unit_parsed_prop { total-units } }
              \int_compare:nNnT \l__siunitx_unit_position_int > 0
                { \__siunitx_unit_format_parsed: }
            }
            {
              \bool_if:NTF \l__siunitx_unit_forbid_literal_bool
                { \msg_error:nnn { siunitx } { literal-unit } {#1} }
                { \__siunitx_unit_format_literal:n {#1} }
            }
        }
        { \__siunitx_unit_format_literal:n {#1} }
      \cs_set_protected:Npx \__siunitx_unit_format_aux:
        {
          \tl_set:Nn \exp_not:N #2
            { \exp_not:V \l__siunitx_unit_formatted_tl }
          \fp_set:Nn \exp_not:N #3
            { \fp_use:N \l__siunitx_unit_prefix_fp }
        }
    \exp_after:wN \group_end:
    \__siunitx_unit_format_aux:
  }
% `\textup{°}` (`mode = text`, `unit-font-command = \textup`, 2606.13010) is text
\cs_new_protected:Npn \lxs_symbol:Nn #1#2 { \mode_if_math:TF {#1} {#2} }
\siunitx_declare_prefix:Nnn \micro { -6 } { \lxs_symbol:Nn \lx@six@micro { µ } }
\siunitx_declare_unit:Nnn \degree { \lxs_symbol:Nn \lx@six@degree { ° } } { prefix-mode = input , quantity-product = { } }
\siunitx_declare_unit:Nnn \arcminute { \lxs_symbol:Nn \lx@six@arcmin { ′ } } { prefix-mode = input , quantity-product = { } }
\siunitx_declare_unit:Nnn \arcsecond { \lxs_symbol:Nn \lx@six@arcsec { ″ } } { prefix-mode = input , quantity-product = { } }
\siunitx_declare_unit:Nn \degreeCelsius { \lxs_symbol:Nn \lx@six@celsius { °C } }
\siunitx_declare_unit:Nn \angstrom { \lxs_symbol:Nn \lx@six@angstrom { \text { \AA } } }
\siunitx_declare_unit:Nn \percent { \lxs_symbol:Nn \lx@six@percent { \c_percent_str } }
% a unit, prefix or qualifier declared by itself keeps the reading it had, the document's own command, or is an Error where it prints
\msg_new:nnn { siunitx } { lx-unit-itself } { '#1'~is~declared~by~itself:~its~earlier~reading~stands. }
\msg_new:nnn { siunitx } { lx-unit-loop } { '#1'~is~declared~by~itself~alone. }
\cs_new_protected:Npn \lxs_unit_loop:n #1 { \msg_error:nnn { siunitx } { lx-unit-loop } {#1} \use:n {#1} }
% #1 what declares the name #2 for the text #3
\cs_new_protected:Npn \lxs_declare:NNn #1#2#3
  {
    \lx@six@declared@by #2 {#3}
      { #1 #2 {#3} }
      { \msg_info:nnx { siunitx } { lx-unit-itself } { \cs_to_str:N #2 } }
      { \cs_set_eq:cN { lxs_own_ \cs_to_str:N #2 : } #2 \exp_args:NNc #1 #2 { lxs_own_ \cs_to_str:N #2 : } }
      { \exp_args:NNx #1 #2 { \exp_not:N \lxs_unit_loop:n { \cs_to_str:N #2 } } }
  }
\cs_new_eq:NN \lxs_declare_unit:Nnn \siunitx_declare_unit:Nnn
\cs_set_protected:Npn \siunitx_declare_unit:Nnn #1#2#3
  {
    \cs_set_protected:Npn \lxs_declare_unit:Nn ##1##2 { \lxs_declare_unit:Nnn ##1 {##2} {#3} }
    \lxs_declare:NNn \lxs_declare_unit:Nn #1 {#2}
  }
\cs_new_eq:NN \lxs_declare_prefix:Nn \siunitx_declare_prefix:Nn
\cs_set_protected:Npn \siunitx_declare_prefix:Nn { \lxs_declare:NNn \lxs_declare_prefix:Nn }
\cs_new_eq:NN \lxs_declare_qualifier:Nn \siunitx_declare_qualifier:Nn
\cs_set_protected:Npn \siunitx_declare_qualifier:Nn { \lxs_declare:NNn \lxs_declare_qualifier:Nn }
\ExplSyntaxOff"#;
