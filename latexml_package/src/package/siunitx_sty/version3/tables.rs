//! S columns: the cell as Perl's reader takes it (`read_si_cell`), its number split, rounded and printed by siunitx, with
//! none of its boxes, which align what a browser aligns (siunitx.sty:5324-6190).

pub(super) const TABLES: &str = r#"\ExplSyntaxOn
\cs_set_protected:cpn { lx@six@column@keys } #1
  {
    \keys_set:nn { siunitx } {#1}
    \bool_set_false:N \l__siunitx_table_text_bool
  }
% a column's colour comes out of its preamble, overhangs and all (colortbl.sty:89): it is no part of the number (2308.01280)
\cs_set_protected:cpn { lx@six@number@cell } #1
  {
    \tl_if_in:nnTF {#1} { \columncolor }
      { \lxs_colored_cell:w #1 \q_stop }
      { \lxs_number_cell:n {#1} }
  }
\cs_new_protected:Npn \lxs_colored_cell:w #1 \columncolor
  {
    \tl_set:Nn \l_lxs_cell_tl {#1}
    \lxs_column_color:w
  }
\NewDocumentCommand \lxs_column_color:w { o m o o }
  {
    \IfNoValueTF {#1} { \columncolor {#2} } { \columncolor [#1] {#2} }
    \lxs_after_color:w \prg_do_nothing:
  }
% (`\prg_do_nothing:` keeps the braces of a cell `{word}`)
\cs_new_protected:Npn \lxs_after_color:w #1 \q_stop
  {
    \tl_put_right:No \l_lxs_cell_tl {#1}
    \exp_args:NV \lxs_number_cell:n \l_lxs_cell_tl
  }
\cs_new_protected:Npn \lxs_number_cell:n #1
  {
    \lxs_trim:nN {#1} \l_lxs_cell_tl
    \__siunitx_table_split:VNNN \l_lxs_cell_tl
      \l__siunitx_table_before_tl \l__siunitx_table_number_tl \l__siunitx_table_after_tl
    \tl_if_empty:NTF \l__siunitx_table_number_tl
      { \__siunitx_table_print_text:V \l__siunitx_table_before_tl }
      {
        \__siunitx_table_print:VVV
          \l__siunitx_table_before_tl \l__siunitx_table_number_tl \l__siunitx_table_after_tl
      }
  }
% in an unparsed cell's formula (`define_unparsed_cell`), unless `table-align-mode = none`, siunitx makes the input markers active, and
% the first one there prints the output's (siunitx.sty:5746-5801)
\cs_set_protected:cpn { lx@si@unparsed@markers }
  { \str_if_eq:eeF { \l__siunitx_table_align_mode_str } { none } { \lxs_activate_markers: } }
\tl_new:N \l_lxs_mathcodes_tl
% (a cell or a `\tablenum` in this formula finds them active, and keeps the codes saved: TeX's marker there calls itself for ever)
\bool_new:N \l_lxs_markers_active_bool
\cs_new_protected:Npn \lxs_activate_markers:
  {
    \bool_if:NF \l_lxs_markers_active_bool
      {
        \bool_set_true:N \l_lxs_markers_active_bool
        \tl_clear:N \l_lxs_mathcodes_tl
        \tl_map_inline:Nn \l_siunitx_number_input_decimal_tl
          {
            \tl_put_right:Nx \l_lxs_mathcodes_tl
              { \char_set_mathcode:nn { \int_eval:n { `##1 } } { \char_value_mathcode:n { `##1 } } }
            \char_set_active_eq:NN ##1 \lxs_first_marker:
            \char_set_mathcode:nn { `##1 } { "8000 }
          }
      }
  }
\cs_new_protected:Npn \lxs_first_marker:
  {
    \bool_set_false:N \l_lxs_markers_active_bool
    \l_lxs_mathcodes_tl
    \lx@si@integer@end
    \use:x { \exp_not:N \lx@wrap [ role=PERIOD,name=decimal-marker ] { \__siunitx_number_output_decimal:nn { \empty } { } } }
  }
\cs_new_protected:Npn \lxs_trim:nN #1#2
  {
    \tl_set:Nn #2 {#1}
    \tl_remove_all:Nn #2 { \ignorespaces }
    \exp_args:NNc \tl_remove_all:Nn #2 { lx@column@trimright }
    \tl_trim_spaces:N #2
  }
\prg_generate_conditional_variant:Nnn \tl_if_head_is_group:n { V } { TF }
% \tablenum (siunitx.sty:9838): its argument is expanded, as a cell a macro collects is, or left to run where it is not parsed
\cs_set_protected:Npn \siunitx_cell_begin:w
  { \bool_if:NTF \l_siunitx_number_parse_bool { \lxs_parsed_cell:w } { \lxs_unparsed_cell:w } }
\cs_new_protected:Npn \lxs_unparsed_cell:w #1 \ignorespaces { #1 \lx@si@unparsed@begin }
\cs_set_protected:Npn \siunitx_cell_end: { \lx@si@column@end }
\cs_new_protected:Npn \lxs_parsed_cell:w #1 \siunitx_cell_end:
  {
    \protected@edef \l__siunitx_table_tmp_tl {#1}
    \lxs_trim:VN \l__siunitx_table_tmp_tl \l__siunitx_table_tmp_tl
    \exp_args:NnV \use:c { lx@six@number@cell } \l__siunitx_table_tmp_tl
  }
\cs_generate_variant:Nn \lxs_trim:nN { V }
\tl_new:N \l_lxs_cell_tl
\bool_new:N \l_lxs_words_bool
% what stands before the number and has no width acts before it is read (`\sisetup{\dots} 1.5`, siunitx.sty:5902; 1811.12113);
% words whose letters look like a number (`\scriptsize (FPR at 5)`, `\bfseries Buffer`, 2010.09470) are text in one piece
\cs_set_protected:Npn \__siunitx_table_print:nnn #1#2#3
  {
    \lxs_if_ignored:nTF {#2}
      { \msg_info:nnn { siunitx } { lx-version-2-unit } { A~cell~whose~number~is~only~ignored~tokens } \l_lxs_cell_tl }
      { \lxs_table_print:nnn {#1} {#2} {#3} }
  }
% a "number" of ignored tokens alone (`input-ignore`, the `\,` of `[km\,s$^{-1}$]`; 1704.01849) is none: the cell is text, as in version 2
\prg_new_protected_conditional:Npnn \lxs_if_ignored:n #1 { TF }
  {
    \tl_set:Nn \l_lxs_n_tl {#1}
    \tl_map_inline:Nn \l__siunitx_number_input_ignore_tl { \tl_remove_all:Nn \l_lxs_n_tl {##1} }
    \tl_if_blank:VTF \l_lxs_n_tl { \prg_return_true: } { \prg_return_false: }
  }
\cs_new_protected:Npn \lxs_table_print:nnn #1#2#3
  {
    \bool_set_false:N \l_lxs_words_bool
    \tl_if_empty:nF {#1} { \lxs_if_reads:nF {#2} { \bool_set_true:N \l_lxs_words_bool } }
    \bool_if:NF \l_lxs_words_bool { \lxs_before:n {#1} }
    \bool_if:NT \l__siunitx_table_auto_round_bool
      {
        \keys_set:nx { siunitx }
          {
            round-mode = places , round-pad = true ,
            round-precision = \exp_after:wN \__siunitx_table_print_format:nnnnnn \l__siunitx_table_format_tl
          }
      }
    \bool_set_false:N \l_lxs_invalid_bool
    \lxs_format:nN {#2} \l__siunitx_table_tmp_tl
    \bool_lazy_or:nnTF { \l_lxs_words_bool } { \bool_lazy_and_p:nn { \l_lxs_invalid_bool } { ! \tl_if_empty_p:n {#3} } }
      { \l_lxs_cell_tl }
      { \box_use_drop:N \l__siunitx_table_before_box \siunitx_print_number:V \l__siunitx_table_tmp_tl #3 }
  }
% #1 runs once where it holds no `\sisetup` (a counter steps once), nor in a box from the first `$` of `$7.5$`
\cs_new_protected:Npn \lxs_before:n #1
  {
    \int_set:Nn \l_tmpa_int { 1 }
    \tl_if_in:nnT {#1} { \sisetup }
      {
        \int_zero:N \l_tmpa_int
        \tl_map_inline:nn {#1} { \tl_if_single_token:nT {##1} { \token_if_math_toggle:NT ##1 { \int_incr:N \l_tmpa_int } } }
      }
    \int_if_odd:nTF { \l_tmpa_int } {#1}
      {
        \hbox_set:Nn \l__siunitx_table_before_box {#1}
        \dim_compare:nNnT { \box_wd:N \l__siunitx_table_before_box } = { 0pt }
          { \box_clear:N \l__siunitx_table_before_box #1 }
      }
  }
\clist_map_inline:nn { center , left , right , none } { \cs_set_eq:cN { __siunitx_table_align_ #1 :n } \use:n }
% the column letters are siunitx's at \begin{document} (siunitx.sty:9908-9918), and before it where no other has them
% (LaTeX's warning: expl3's own only reaches the terminal)
\cs_set_protected:Npn \__siunitx_declare_column:Nnn #1#2#3
  {
    \cs_if_eq:ccF { NC@rewrite@ #1 } { lx@six@number@column }
      {
        \cs_if_exist:cT { NC@rewrite@ #1 }
          { \PackageWarning { siunitx } { Tabular~column~type~" #1"~overwritten~with~siunitx~definition. } }
        \cs_set_eq:cc { NC@rewrite@ #1 } { lx@six@number@column }
      }
  }
\tl_map_inline:Nn \l__siunitx_column_type_tl
  { \cs_if_exist:cF { NC@rewrite@ #1 } { \cs_set_eq:cc { NC@rewrite@ #1 } { lx@six@number@column } } }
% under mdwtab siunitx declares them at \begin{document} by \newcolumntype, around its own reader (siunitx.sty:9346-9371):
% it finds no letter there, and the binding declares each after it, without a warning, as siunitx does (2608.04189)
\tl_new:N \l_lxs_column_type_tl
\AddToHook { begindocument / before }
  {
    \@ifpackageloaded { mdwtab }
      { \tl_set_eq:NN \l_lxs_column_type_tl \l__siunitx_column_type_tl \tl_clear:N \l__siunitx_column_type_tl }
      { }
  }
\cs_new_protected:Npn \lxs_mdwtab_columns:
  {
    \tl_if_empty:NT \l__siunitx_column_type_tl { \tl_set_eq:NN \l__siunitx_column_type_tl \l_lxs_column_type_tl }
    \tl_map_inline:Nn \l__siunitx_column_type_tl { \cs_set_eq:cc { NC@rewrite@ ##1 } { lx@six@number@column } }
  }
\AtBeginDocument { \@ifpackageloaded { mdwtab } { \lxs_mdwtab_columns: } { } }
\cs_if_exist:cF { NC@rewrite@s } { \cs_set_eq:cc { NC@rewrite@s } { lx@six@unit@column } }
% a column of units (version 2's): its unit names stand still while the cell is read
\cs_set_protected:cpn { lx@si@column@parse }
  {
    \seq_map_inline:Nn \l_siunitx_unit_symbolic_seq { \cs_set_protected:Npn ##1 { } }
    \use:c { lx@six@read@unit@cell }
  }
\cs_set_protected:cpn { lx@six@unit@cell } #1
  {
    \lxs_trim:nN {#1} \l__siunitx_tmp_tl
    \tl_if_head_is_group:VTF \l__siunitx_tmp_tl
      { \l__siunitx_tmp_tl }
      { \exp_args:NV \siunitx_unit_format:nN \l__siunitx_tmp_tl \l__siunitx_tmp_tl \siunitx_print_unit:V
          \l__siunitx_tmp_tl }
  }
\ExplSyntaxOff"#;
