//! Lists, ranges and products: one formula whose content is `list`, `range` or a product of the items.

/// `\__siunitx_list_aux:` (siunitx.sty:4372), `\__siunitx_product_aux:` (:4434), `\__siunitx_range_aux:` (:4495) tell the
/// kind; `\__siunitx_compound_format_aux:nnn` (:3985) and `…_parsed_aux:n` (:4047) format the items,
/// `…_print:N` (:4201) and `…_quantity_auxii:nn` (:4170) print them.
pub(super) const COMPOUNDS: &str = r#"\ExplSyntaxOn
\tl_new:N \l_lxs_kind_tl
\cs_new_eq:NN \lxs_list_aux: \__siunitx_list_aux: \cs_set_protected:Npn \__siunitx_list_aux: { \lxs_list_aux:
    \tl_set:Nn \l_lxs_kind_tl { list } }
\cs_new_eq:NN \lxs_range_aux: \__siunitx_range_aux: \cs_set_protected:Npn \__siunitx_range_aux: { \lxs_range_aux:
    \tl_set:Nn \l_lxs_kind_tl { range } }
\cs_new_eq:NN \lxs_product_aux: \__siunitx_product_aux: \cs_set_protected:Npn \__siunitx_product_aux: {
    \lxs_product_aux: \tl_set:Nn \l_lxs_kind_tl { product } }
% brackets round `1.2 \pm 0.1` only where the item has its own unit (siunitx.sty:4322). No `&&`: quantikz makes `&`
% active (tikzlibraryquantikz.code.tex:125; 2507.08570, 2506.15426)
\bool_new:N \l_lxs_item_bool
\cs_new_protected:Npn \lxs_item:
  { \bool_set_true:N \l_lxs_item_bool \bool_set:Nn \l_lxs_bracket_bool
      { \bool_lazy_and_p:nn { \l__siunitx_compound_unit_bool } { \l__siunitx_compound_unit_repeat_bool } } }
\cs_set_protected:Npn \__siunitx_compound_parsed_aux:n #1
  {
    \lxs_item:
    \lxs_format:nN {#1} \l__siunitx_compound_tmp_tl
    \seq_put_right:NV \l__siunitx_compound_tmp_seq \l__siunitx_compound_tmp_tl
  }
% the first item (its unit is formatted with it), and an exponent taken out for the whole list
\cs_set_protected:Npn \__siunitx_compound_format_aux:nnn #1#2#3
  {
    \lxs_parse:nNF {#1} \l__siunitx_compound_tmp_tl { }
    \bool_if:NTF \l__siunitx_compound_unit_bool
      { \__siunitx_compound_format_units:nn {#2} {#3} }
      { \siunitx_number_process:NN \l__siunitx_compound_tmp_tl \l__siunitx_compound_first_tl }
    \lxs_item:
    \tl_if_empty:NTF \l__siunitx_compound_first_tl
      { \lxs_refused:nN {#1} \l__siunitx_compound_tmp_tl }
      {
        \bool_lazy_and:nnTF { \l__siunitx_compound_exp_combine_bool } { \int_compare_p:nNn { \tl_count:n {#2} } > 0 }
          { \exp_after:wN \lxs_extract_exponent:nnnnnnn \l__siunitx_compound_first_tl }
          { \tl_set:Nx \l__siunitx_compound_tmp_tl { \siunitx_number_output:N \l__siunitx_compound_first_tl } }
      }
    \seq_put_right:NV \l__siunitx_compound_tmp_seq \l__siunitx_compound_tmp_tl
    \tl_map_function:nN {#2} \__siunitx_compound_parsed:n
  }
\cs_new_protected:Npn \lxs_extract_exponent:nnnnnnn #1#2#3#4#5#6#7
  {
    \tl_set:Nx \l__siunitx_compound_tmp_tl { \__siunitx_number_output:nnnnnnn {#1}{#2}{#3}{#4}{#5}{ }{ 0 }{ } }
    \tl_set:Nx \l__siunitx_compound_exp_tl { \lxs_exp:nT {#7} { \lxs_pow:nn {#6}{#7} } }
    \keys_set:nn { siunitx } { drop-exponent = true , exponent-mode = fixed , fixed-exponent = #6 0 #7 }
  }
\cs_new_eq:NN \lxs_compound_print:N \__siunitx_compound_print:N
\cs_set_protected:Npn \__siunitx_compound_print:N #1
  {
    \int_compare:nNnTF { \seq_count:N \l__siunitx_compound_tmp_seq } < 2
      { \lxs_compound_print:N #1 }
      {
        \tl_if_empty:NTF \l__siunitx_compound_exp_tl
          { \lxs_math:n { \lxs_compound:N #1 } }
          {
            \lxs_math:n
              {
                \lxs_infix:nnnn { \lxs_times:V \l__siunitx_number_exponent_product_tl } { } { }
                  {
                    {
                      \bool_if:NTF \l__siunitx_compound_exp_bracket_bool
                        { \lx@wrap { \siunitx_print_number:V \l__siunitx_compound_bracket_open_tl \lxs_compound:N #1
                            \siunitx_print_number:V \l__siunitx_compound_bracket_close_tl } }
                        { \lxs_compound:N #1 }
                    }
                    { \siunitx_print_number:V \l__siunitx_compound_exp_tl }
                  }
              }
          }
      }
  }
\cs_new_protected:Npn \lxs_compound:N #1
  {
    \tl_clear:N \l_lxs_n_tl
    \seq_map_inline:Nn \l__siunitx_compound_tmp_seq { \tl_put_right:Nn \l_lxs_n_tl { { #1 {##1} } } }
    \str_if_eq:VnTF \l_lxs_kind_tl { product }
      { \exp_args:NnnnV \lxs_infix:nnnn { \lxs_product_sign: } { } { } \l_lxs_n_tl }
      { \exp_args:NVV \lxs_list:nn \l_lxs_kind_tl \l_lxs_n_tl }
  }
\cs_generate_variant:Nn \lxs_times:n { V }
% `product-mode = phrase`: "5 by 100" (siunitx.sty:4434)
\cs_new_protected:Npn \lxs_product_sign:
  {
    \bool_if:NTF \l__siunitx_product_phrase_bool
      { \lx@wrap [ role=MULOP,meaning=times ] { \exp_args:NV \lxs_text:n \l__siunitx_product_phrase_tl } }
      { \lxs_times:V \l__siunitx_product_symbol_tl }
  }
\cs_set_protected:Npn \__siunitx_compound_quantity_auxii:nn #1#2
  {
    \bool_if:NT \l__siunitx_compound_unit_bracket_bool { \bool_set_true:N \l__siunitx_compound_exp_bracket_bool }
    \bool_if:NT \l__siunitx_compound_unit_repeat_bool { \bool_set_false:N \l__siunitx_compound_exp_combine_bool }
    \bool_lazy_or:nnT { \l__siunitx_compound_unit_bracket_bool } { ! \l__siunitx_compound_unit_repeat_bool }
      { \bool_set_false:N \l_siunitx_number_bracket_ambiguous_bool }
    \bool_set_true:N \l__siunitx_compound_unit_bool
    \__siunitx_compound_format:nn {#1} {#2}
    \bool_if:NF \l_siunitx_number_parse_bool { \siunitx_unit_format:nN {#2} \l__siunitx_compound_unit_tl }
    \str_if_eq:VnT \l_siunitx_quantity_prefix_mode_tl { combine-exponent } { \tl_clear:N \l__siunitx_compound_exp_tl }
    \bool_if:NTF \l__siunitx_compound_unit_repeat_bool
      { \__siunitx_compound_print:N \__siunitx_compound_print_quantity:e }
      {
        \lxs_math:n
          {
            \lxs_infix:nnnn { \lxs_times:V \l__siunitx_quantity_product_tl } { } { }
              {
                {
                  \bool_lazy_and:nnTF { \l__siunitx_compound_unit_bracket_bool } { \tl_if_empty_p:N
                      \l__siunitx_compound_exp_tl }
                    { \lx@wrap { \siunitx_print_number:V \l__siunitx_compound_bracket_open_tl
                        \__siunitx_compound_print:N \siunitx_print_number:e \siunitx_print_number:V
                        \l__siunitx_compound_bracket_close_tl } }
                    { \__siunitx_compound_print:N \siunitx_print_number:e }
                }
                { \siunitx_print_unit:V \l__siunitx_compound_unit_tl }
              }
          }
      }
  }
% A separator is text with the space it states and no other; in a formula TeX's 3mu follow its own comma or semicolon.
\cs_new_protected:Npn \lxs_sep:n #1
  {
    \bool_if:NTF \l_lxs_text_around_bool { \use_ii:nn }
      { \tl_if_in:nnTF {#1} { , } { \use_i:nn } { \tl_if_in:nnTF {#1} { ; } } }
      { \lx@wrap [ role=PUNCT ] } { \lx@wrap [ role=PUNCT, rpadding=0pt ] }
      { \bool_if:NTF \l__siunitx_compound_separator_text_bool { \lxs_text:n {#1} } {#1} }
  }
% ` to ` is one text (siunitx.sty:4637 has `\text { \GetTranslation … }` between spaces)
\cs_new_protected:Npn \lxs_text:n #1
  {
    \tl_set:Nn \l_lxs_n_tl {#1}
    \tl_replace_all:Nnn \l_lxs_n_tl { \text } { \use:n }
    \exp_args:NV \text \l_lxs_n_tl
  }
\cs_generate_variant:Nn \lxs_sep:n { V }
% `range-open-phrase = {from }`, set as text as it comes (siunitx.sty:4670-4678); the default (:5046-5062) tests a
% translation and mostly prints nothing, so it is expanded to know that
\cs_set_protected:Npn \__siunitx_compound_print_boundary:n #1
  {
    \bool_if:NTF \l__siunitx_compound_boundary_text_bool
      {
        \str_if_in:nnTF {#1} { \GetTranslation }
          { \protected@edef \l_lxs_n_tl {#1} } { \tl_set:Nn \l_lxs_n_tl {#1} }
        \tl_if_blank:VF \l_lxs_n_tl { \lx@wrap [ role=PUNCT, rpadding=0pt ] { \exp_args:NV \lxs_text:n \l_lxs_n_tl } }
      }
      { \tl_if_blank:nF {#1} { \siunitx_print_number:n {#1} } }
  }
\cs_new_protected:Npn \lxs_list:nn #1#2
  {
    \tl_clear:N \l_lxs_p_tl \tl_clear:N \l_lxs_d_tl \int_zero:N \l_lxs_b_int
    \tl_map_inline:nn {#2}
      {
        \int_gincr:c { c@@lx@xmarg } \int_incr:N \l_lxs_b_int
        \int_compare:nNnF \l_lxs_b_int = 1
          { \tl_put_right:Nx \l_lxs_p_tl { \exp_not:N \lxs_sep:V \int_compare:nNnTF { \tl_count:n {#2} } = 2 {
              \exp_not:N \l__siunitx_compound_separator_pair_tl }
              { \int_compare:nNnTF { \tl_count:n {#2} } = \l_lxs_b_int { \exp_not:N
                  \l__siunitx_compound_separator_final_tl } { \exp_not:N \l__siunitx_compound_separator_tl } } } }
        \tl_put_right:Nx \l_lxs_d_tl { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } } }
        \tl_put_right:Nx \l_lxs_p_tl { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {##1} } }
      }
    \use:x { \exp_not:N \lx@dual [ revert_as=presentation ] { \exp_not:N \lx@apply { \exp_not:N \lx@symbol [
        meaning=#1 ] { } } { \exp_not:V \l_lxs_d_tl } } { \exp_not:N \lx@wrap { \exp_not:N
        \__siunitx_compound_print_boundary:V \exp_not:N \l__siunitx_compound_boundary_open_tl \exp_not:V \l_lxs_p_tl
        \exp_not:N \__siunitx_compound_print_boundary:V \exp_not:N \l__siunitx_compound_boundary_close_tl } } }
  }
\ExplSyntaxOff"#;
