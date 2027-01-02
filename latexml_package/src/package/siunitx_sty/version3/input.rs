//! What siunitx version 2 read and version 3 refuses: its options, number forms and lone prefixes. A paper of its years
//! converts without an Error at arXiv, so each is read here with an Info.

/// Before the package: `incompatible-package` (siunitx.sty:54-70) is a Warning, since the packages work together here;
/// the options only version 2 has (siunitx-v2.sty, its siunitx-version-1.cfg) are known, those with a use here
/// kept, the others logged; the document's own commands of version 3's names are put aside (version 2 left them free).
pub(super) const OPTIONS: &str = r#"\ExplSyntaxOn
\msg_redirect_name:nnn { siunitx } { incompatible-package } { warning }
\msg_new:nnn { siunitx } { lx-version-2-option } { Option~'#1'~of~siunitx~version~2~is~not~used. }
\clist_map_inline:nn
  {
    addsign , allowlitunits , allowoptarg , allowoptargs , allowzeroexp , angformat , anglesep , astroang ,
    closeerr , closefrac , closerange , colorall , colorneg , colorunits , colorvalues , colour , colourall ,
    colourneg , colourunits , colourvalues , copy-complex-root , copy-decimal-marker , debug ,
    detect-italic , detectdisplay , digitsep , dp , emulate , errspace , expbase , expproduct , fixdp , fixsf ,
    group-decimal-digits , group-integer-digits , inlinebold , loctolang , log , math-arcminute , mathcelsius ,
    mathdegree , mathminute , mathmu , mathrm , mathscelsius , mathsdegree , mathsecond , mathsf , mathsminute ,
    mathsmu , mathsrm , mathssecond , mathssf , mathstt , mathtt , negcolor , negcolour , noload , numaddn ,
    numcloseerr , numdecimal , numdigits , numdiv , numexp , numgobble , numopenerr , numprod , numsign , obeyall ,
    obeybold , obeyfamily , obeyitalic , obeymode , openerr , openfrac , openrange , padangle , padnumber , per ,
    prefixbase , prefixproduct , prefixsymbolic , prespace , preunit , redefine-symbols , redefsymbols , repeatunits ,
    retainplus , seperr , sepfour , sign , stickyper , strict , strictarc , tabalign , tabalignexp , tabautofit ,
    tabexpalign , tabformat , table-unit-alignment , tabnumalign , tabparseonly , tabtextalign , tabunitalign ,
    textcelsius , textdegree , textminute , textmode , textmu , textrm , textsecond , textsf , texttt , tightpm ,
    tophrase , trapambigerr , trapambigfrac , trapambigrange , unitcolor , unitcolour , unitmathrm , unitmathsf ,
    unitmathsrm , unitmathssf , unitmathstt , unitmathtt , unitmode , unitsep , unitspace , valuecolor ,
    valuecolour , valuemathrm , valuemathsf , valuemathsrm , valuemathssf , valuemathstt , valuemathtt , valuemode ,
    valuesep , xspace
  }
  { \keys_define:nn { siunitx } { #1 .code:n = { \msg_info:nnn { siunitx } { lx-version-2-option } {#1} } } }
\msg_new:nnn { siunitx } { lx-version-2-value } { Version~2's~'#1'~is~read~as~'#2'. }
\cs_new_protected:Npn \lxs_old_value:nn #1#2
  { \msg_info:nnnn { siunitx } { lx-version-2-value } {#1} {#2} \keys_set:nn { siunitx } {#2} }
\bool_new:N \l_lxs_version_i_bool
\keys_define:nn { siunitx }
  {
    alsoload .code:n = { \msg_info:nnn { siunitx } { lx-version-2-option } { alsoload } \bool_set_true:N
        \l_lxs_version_i_bool } ,
    load .meta:n = { alsoload = {#1} } ,
    decimalsymbol .code:n =
      {
        \msg_info:nnn { siunitx } { lx-version-2-option } { decimalsymbol }
        \str_case:nnF {#1}
          { { comma } { \keys_set:nn { siunitx } { output-decimal-marker = { , } } } { fullstop } { }
            { period } { } { stop } { } { cdot } { \keys_set:nn { siunitx } { output-decimal-marker = \cdot } }
            { tightcdot } { \keys_set:nn { siunitx } { output-decimal-marker = \cdot } } }
          { \keys_set:nn { siunitx } { output-decimal-marker = {#1} } }
      } ,
    input-product .tl_set:N = \l_lxs_input_product_tl ,
    input-product .initial:n = x ,
    output-quotient .tl_set:N = \l_lxs_output_quotient_tl ,
    output-quotient .initial:n = / ,
    input-complex-roots .meta:n = { input-complex-root = {#1} } ,
    number-angle-separator .meta:n = { number-angle-product = {#1} } ,
    inter-unit-separator .code:n = { \lxs_old_value:nn { inter-unit-separator } { inter-unit-product = {#1} } } ,
    round-mode / off .code:n = { \lxs_old_value:nn { round-mode = off } { round-mode = none } } ,
    product-units / brackets-power .code:n = { \lxs_old_value:nn { product-units = brackets-power } { product-units = bracket-power } } ,
    group-four-digits .default:n = true ,
  }
\clist_const:Nn \c_lxs_new_names_clist { qty , unit , qtylist , qtyproduct , qtyrange , numproduct , complexnum ,
    complexqty , duration }
\clist_map_inline:Nn \c_lxs_new_names_clist
  {
    \cs_if_free:cF {#1}
      { \exp_args:Ncc \NewCommandCopy { lxs_document_ #1 : } {#1} \cs_undefine:c {#1} } % `\NewDocumentCommand`'s code too
  }
\ExplSyntaxOff"#;

/// The file read as `siunitx/siunitx` declares itself siunitx.sty, not a package of another name (latex.ltx:18471).
pub(super) const NAME: &str = r#"\ExplSyntaxOn
\cs_new_eq:NN \lxs_provides:nnnn \ProvidesExplPackage
\cs_gset_protected:Npn \ProvidesExplPackage #1
  { \cs_gset_eq:NN \ProvidesExplPackage \lxs_provides:nnnn \ProvidesExplFile { #1 .sty } }
\ExplSyntaxOff"#;

/// After it: a number version 3 refuses is version 2's product, quotient, complex number or symbol (`2\pi`, siunitx-v2.sty:1021),
/// else siunitx's Error; a prefix alone prints (siunitx.sty:6781 `dangling-part`); outside a unit `\per`, `\of`, `\highlight`,
/// `\tothe` and `\raiseto` keep their content, siunitx's other names are its `\ERROR` (siunitx.sty:8771).
pub(super) const INPUT: &str = r#"\ExplSyntaxOn
\clist_map_inline:Nn \c_lxs_new_names_clist
  {
    \cs_if_exist:cTF { lxs_document_ #1 : }
      { \exp_args:Ncc \DeclareCommandCopy {#1} { lxs_document_ #1 : } } { \use:c { lx@six@later@name } {#1} }
  }
\keys_define:nn { siunitx }
  {
    output-product .meta:n = { product-symbol = {#1} } ,
  }
% an option siunitx has no more is its Warning (siunitx.sty:8860), once, by LaTeX: expl3's own only reaches the terminal
\cs_set_protected:Npn \__siunitx_option_removed:n #1
  {
    \cs_if_exist:cF { lxs_removed_ #1 : }
      { \cs_gset_nopar:cpn { lxs_removed_ #1 : } { } \PackageWarning { siunitx } { Option~" #1"~has~been~removed~in~this~release. } }
  }
\clist_map_inline:nn { abbreviations , binary-units , load-configurations , version-1-compatibility }
  { \cs_gset_nopar:cpn { lxs_removed_ #1 : } { } } % what they loaded is always there now
% siunitx's own names two variables no release has (siunitx.sty:10299)
\cs_if_exist:NT \SendSettingsToPgf { \RenewDocumentCommand \SendSettingsToPgf { } { } }
\msg_new:nnn { siunitx } { lx-version-2-number } { The~number~'#1'~is~read~as~siunitx~version~2~read~it. }
\msg_new:nnn { siunitx } { lx-prefix-alone } { A~prefix~stands~without~a~unit. }
\bool_new:N \l_lxs_invalid_bool \bool_new:N \l_lxs_reads_bool \bool_new:N \l_lxs_split_bool
\tl_new:N \l_lxs_in_tl
\tl_new:N \l_lxs_out_tl
\seq_new:N \l_lxs_in_seq
% a group in a number, met where siunitx has expanded it and its delimited arguments have stripped a whole side (`3e{-4}`, `{1.5}e3`,
% siunitx.sty:421-448; 2212.04408, 2409.11649, 2504.12741, 2508.07275, 2602.17496): an empty one version 3 reads for ever; one that is a
% single token or digits in a row is read as if unbraced, any other refused, neither leaking its last tokens (`{0.5}` prints "5")
\bool_new:N \l_lxs_group_bool
\cs_new_eq:NN \lxs_parse_comparator: \__siunitx_number_parse_comparator:
\cs_set_protected:Npn \__siunitx_number_parse_comparator:
  {
    \exp_args:NVV \str_if_in:nnTF \l__siunitx_number_arg_tl \c_left_brace_str
      {
        \bool_set_true:N \l_lxs_group_bool
        \exp_args:NV \str_if_in:nnT \l__siunitx_number_arg_tl { { } }
          { \regex_replace_all:nnN { \cB. \cE. } { } \l__siunitx_number_arg_tl } % never for each number (2304.09409 took 2.7 times as long)
        \tl_if_empty:NF \l__siunitx_number_arg_tl { \lxs_parse_comparator: }
      }
      { \bool_set_false:N \l_lxs_group_bool \lxs_parse_comparator: }
  }
% #1 without its braces in \l_lxs_n_tl
\prg_new_protected_conditional:Npnn \lxs_if_ungrouped:n #1 { TF }
  {
    \bool_set_true:N \l_lxs_reads_bool
    \tl_clear:N \l_lxs_n_tl
    \tl_map_inline:nn {#1}
      {
        \tl_if_single_token:nF {##1}
          { \tl_if_in:NnF \l__siunitx_number_input_digit_tl {##1} { \tl_map_break:n { \bool_set_false:N \l_lxs_reads_bool } } }
        \tl_if_head_is_group:nTF {##1} { \tl_put_right:Nn \l_lxs_n_tl { {##1} } } { \tl_put_right:Nn \l_lxs_n_tl {##1} }
      }
    \bool_if:NTF \l_lxs_reads_bool { \prg_return_true: } { \prg_return_false: }
  }
\prg_generate_conditional_variant:Nnn \lxs_if_ungrouped:n { V } { TF }
\cs_new_eq:NN \lxs_parse_loop: \__siunitx_number_parse_loop:
\cs_set_protected:Npn \__siunitx_number_parse_loop:
  { \bool_if:NTF \l_lxs_group_bool { \lxs_parse_groups: } { \lxs_parse_loop: } }
% (`1.{55}`, `1.5({0.3})`: siunitx itself takes the braces off after a decimal marker and in the brackets, siunitx.sty:647-666, :694-725)
\cs_new_protected:Npn \lxs_parse_groups:
  {
    \lxs_if_ungrouped:VTF \l__siunitx_number_arg_tl
      { \tl_set_eq:NN \l__siunitx_number_arg_tl \l_lxs_n_tl \lxs_parse_loop: }
      {
        \regex_replace_once:nnNTF { ( [\.,] | \( [^\)\cB.\cE.]* ) \cB. ( [^\cB.\cE.]* ) \cE. } { \1 \2 } \l__siunitx_number_arg_tl
          { \lxs_parse_groups: }
          { \__siunitx_number_parse_loop_break:w \q_recursion_stop }
      }
  }
\cs_new_eq:NN \lxs_parse_exponent:nn \__siunitx_number_parse_exponent_auxiv:nn
\cs_set_protected:Npn \__siunitx_number_parse_exponent_auxiv:nn #1#2
  {
    \bool_if:NTF \l_lxs_group_bool
      {
        \lxs_if_ungrouped:nTF {#2} { \exp_args:NnV \lxs_parse_exponent:nn {#1} \l_lxs_n_tl }
          { \tl_clear:N \l__siunitx_number_parsed_tl }
      }
      { \lxs_parse_exponent:nn {#1} {#2} }
  }
% #1 a number, #2 its parsed form, emptied by the parser where it refused the number
\prg_new_protected_conditional:Npnn \lxs_parse:nN #1#2 { TF , F }
  {
    \bool_set_true:N \l__siunitx_number_validate_bool
    \siunitx_number_parse:nN {#1} #2
    \bool_set_false:N \l__siunitx_number_validate_bool
    \bool_lazy_and:nnTF { \tl_if_empty_p:N #2 } { ! \tl_if_blank_p:n {#1} }
      { \prg_return_false: } { \prg_return_true: }
  }
\cs_new_protected:Npn \lxs_format:nN #1#2
  {
    \bool_if:NTF \l_siunitx_number_parse_bool
      {
        \lxs_parse:nNTF {#1} #2
          {
            \tl_if_empty:NF #2
              {
                \siunitx_number_process:NN #2 #2
                \tl_set:Nx #2 { \siunitx_number_output:N #2 }
              }
          }
          { \lxs_refused:nN {#1} #2 }
      }
      { \tl_set:Nn #2 { \ensuremath {#1} } }
  }
\cs_generate_variant:Nn \lxs_format:nN { V }
% whether version 2 read #1: a number, `2\pi`, a complex number, or parts of such round one separator
\prg_new_protected_conditional:Npnn \lxs_if_reads:n #1 { F }
  {
    \group_begin:
      \tl_set:Nn \l_lxs_in_tl {#1}
      \bool_set:Nn \l_lxs_reads_bool { ! \tl_if_blank_p:n {#1} }
      \bool_if:NT \l_lxs_reads_bool
        {
          \siunitx_if_number:nF {#1}
            {
              \lxs_if_version_ii:TF { }
                {
                  \lxs_if_complex:TF { }
                    { \lxs_if_split:nTF { / } { } { \lxs_if_split:VTF \l_lxs_input_product_tl { } { \bool_set_false:N \l_lxs_reads_bool } } }
                }
            }
        }
    \bool_if:NTF \l_lxs_reads_bool { \group_end: \prg_return_true: } { \group_end: \prg_return_false: }
  }
% (an item of a list, a range or a product is one number: siunitx's Error)
\prg_new_protected_conditional:Npnn \lxs_if_split:n #1 { TF }
  {
    \seq_set_split:NnV \l_lxs_in_seq {#1} \l_lxs_in_tl
    \bool_set:Nn \l_lxs_split_bool 
      { \bool_lazy_and_p:nn { ! \l_lxs_item_bool } { \int_compare_p:nNn { \seq_count:N \l_lxs_in_seq } > 1 } }
    \bool_if:NT \l_lxs_split_bool
      { \seq_map_inline:Nn \l_lxs_in_seq { \lxs_if_reads:nF {##1} { \seq_map_break:n { \bool_set_false:N \l_lxs_split_bool } } } }
    \bool_if:NTF \l_lxs_split_bool { \prg_return_true: } { \prg_return_false: }
  }
\prg_generate_conditional_variant:Nnn \lxs_if_split:n { V } { TF }
\prg_new_protected_conditional:Npnn \lxs_if_complex: { TF }
  {
    \lxs_if_has_root:TF
      {
        \group_begin:
          \bool_set_false:N \l_lxs_refused_bool
          \bool_set_true:N \l__siunitx_number_validate_bool
          \cs_set_eq:NN \msg_error:nnn \use_none:nnn
          \exp_args:NV \__siunitx_complex_expand:n \l_lxs_in_tl
          \__siunitx_complex_parse:V \l__siunitx_complex_arg_tl
        \bool_lazy_or:nnTF { \l_lxs_refused_bool } { \tl_if_empty_p:N \l__siunitx_complex_img_tl }
          { \group_end: \prg_return_false: } { \group_end: \prg_return_true: }
      }
      { \prg_return_false: }
  }
% (in a cell, version 2 took what follows a command for text)
\cs_new_protected:Npn \lxs_refused:nN #1#2
  {
    \protected@edef \l_lxs_in_tl {#1}
    \tl_if_blank:VTF \l_lxs_in_tl { \tl_clear:N #2 } { \lxs_refused:N #2 }
  }
% #1 the result, \l_lxs_in_tl the number
\cs_new_protected:Npn \lxs_refused:N #1
  {
    \lxs_if_split:VTF \l_lxs_input_product_tl
      { \lxs_split:nN { \lxs_times:V \l__siunitx_product_symbol_tl } #1 }
      {
        \lxs_if_split:nTF { / }
          { \lxs_split:nN { \lxs_divide:n { \l_lxs_output_quotient_tl } } #1 }
          {
            \lxs_if_complex:TF
              { \tl_set:Nx #1 { \exp_not:N \siunitx_complex_number:n { \exp_not:V \l_lxs_in_tl } } }
              {
                \lxs_if_version_ii:TF
                  { \msg_info:nnx { siunitx } { lx-version-2-number } { \exp_not:V \l_lxs_in_tl } }
                  {
                    \bool_set_true:N \l_lxs_invalid_bool
                    \exp_args:NV \tl_if_head_eq_catcode:nNTF \l__siunitx_table_before_tl \scan_stop:
                      { \msg_info:nnx { siunitx } { lx-version-2-number } { \exp_not:V \l_lxs_in_tl } }
                      { \msg_error:nnx { siunitx } { invalid-number } { \exp_not:V \l_lxs_in_tl } }
                  }
                \tl_set:Nx #1 { \exp_not:N \lx@wrap { \exp_not:V \l_lxs_in_tl } }
              }
          }
      }
  }
% the parts found by \lxs_if_split:n
\cs_new_protected:Npn \lxs_split:nN #1#2
  {
    \tl_set:Nn #2 { }
    \seq_map_inline:Nn \l_lxs_in_seq
      { \tl_put_right:Nn #2 { { \lxs_format:nN {##1} \l_lxs_out_tl \tl_use:N \l_lxs_out_tl } } }
    \tl_set:Nx #2 { \exp_not:N \lxs_infix:nnnn { \exp_not:n {#1} } { } { } { \exp_not:V #2 } }
  }
\prg_new_protected_conditional:Npnn \lxs_if_has_root: { TF }
  {
    \bool_set_false:N \l_tmpa_bool
    \exp_args:NV \tl_map_inline:nn \l__siunitx_complex_input_root_tl
      { \tl_if_in:NnT \l_lxs_in_tl {##1} { \tl_map_break:n { \bool_set_true:N \l_tmpa_bool } } }
    \bool_if:NTF \l_tmpa_bool { \prg_return_true: } { \prg_return_false: }
  }
% the symbols of version 2's numbers alone (`input-symbols`, siunitx-v2.sty:1021): what else version 3 refuses, 2 did too
\tl_const:Nn \c_lxs_version_ii_tl { \dots \pi }
\prg_new_protected_conditional:Npnn \lxs_if_version_ii: { TF }
  {
    \bool_set_true:N \l_tmpa_bool
    \bool_set_false:N \l_tmpb_bool
    \tl_map_inline:Nn \l_lxs_in_tl
      {
        \tl_if_single_token:nTF {##1}
          {
            \tl_if_in:NnTF \c_lxs_version_ii_tl {##1} { \bool_set_true:N \l_tmpb_bool }
              { \siunitx_if_number_token:NF ##1 { \tl_map_break:n { \bool_set_false:N \l_tmpa_bool } } }
          }
          { \tl_map_break:n { \bool_set_false:N \l_tmpa_bool } }
      }
    \bool_lazy_and:nnTF { \l_tmpa_bool } { \l_tmpb_bool } { \prg_return_true: } { \prg_return_false: }
  }
\cs_new_eq:NN \lxs_command_create: \siunitx_command_create:
\cs_set_protected:Npn \siunitx_command_create:
  {
    \seq_clear:N \l_lxs_in_seq
    \clist_map_inline:nn { per , of , highlight , tothe , raiseto , cancel }
      { \cs_if_free:cT {##1} { \seq_put_right:Nn \l_lxs_in_seq {##1} } }
    \lxs_command_create:
    \cs_set_protected:Npn \lxs_tmp: { \ERROR }
    \seq_map_inline:Nn \l_siunitx_unit_symbolic_seq
      { \cs_if_eq:NNT ##1 \lxs_tmp: { \cs_set_protected:Npn ##1 { \lxs_outside:N ##1 } } }
    \bool_if:NF \l__siunitx_command_create_bool { \lxs_leave:N \C \lxs_leave:N \F \lxs_leave:N \H \lxs_leave:N \T }
    \seq_map_inline:Nn \l_lxs_in_seq { \cs_set_eq:cc {##1} { lxs_outside_ ##1 : } }
    \cs_if_exist:NT \DeclareTranslationFallback
      { \DeclareTranslationFallback { to~(numerical~range) } { to } \DeclareTranslationFallback { and } { and } }
  }
% abbreviations new in version 3 stay the document's own names (`\tikzmath{\T=100;}`, 2305.09832)
\cs_new_protected:Npn \lxs_leave:N #1
  { \cs_set_protected:Npn \lxs_tmp: { \lxs_outside:N #1 } \cs_if_eq:NNT #1 \lxs_tmp: { \cs_undefine:N #1 } }
% `\ERROR` as in siunitx (siunitx.sty:8779), but in the literal part of a unit (`\DeclareSIUnit\ifb{\femto\barn^{-1}}`), where version 2 prints it
\cs_new_protected:Npn \lxs_outside:N #1
  {
    \bool_if:NTF \l_lxs_in_unit_bool
      {
        \group_begin: % its ink: the name is the whole unit's
          \siunitx_unit_format:nN {#1} \l__siunitx_tmp_tl
          \cs_set_eq:NN \lx@unit \use_ii:nn
          \tl_use:N \l__siunitx_tmp_tl
        \group_end:
      }
      { \ERROR }
  }
\cs_new_protected:cpn { lxs_outside_per: } { / }
\cs_new_protected:cpn { lxs_outside_of: } #1 { (#1) }
\cs_new_protected:cpn { lxs_outside_highlight: } #1 {#1}
\cs_new_protected:cpn { lxs_outside_cancel: } #1 { \ERROR #1 } % the document's to load (siunitx.sty:6361)
\cs_new_protected:cpn { lxs_outside_tothe: } #1 { \textsuperscript {#1} }
\cs_new_protected:cpn { lxs_outside_raiseto: } #1 { \textsuperscript {#1} }
\exp_args:Nv \str_if_in:nnT { opt@siunitx.sty } { version-1-compatibility } { \bool_set_true:N \l_lxs_version_i_bool }
\cs_if_free:NT \SendSettingsToPgf { \cs_new_protected:Npn \SendSettingsToPgf { } }
\RenewDocumentCommand \num { O { } m }
  {
    \group_begin:
      \keys_set:nn { siunitx } {#1}
      \lxs_format:nN {#2} \l__siunitx_tmp_tl
      \siunitx_print_number:V \l__siunitx_tmp_tl
    \group_end:
  }
% the unit before the number (siunitx.sty:10235-10249) and the quantity are one formula
% (`disable-deprecated-commands`, 3.5.0, leaves `\SI` free)
\cs_if_exist:cT { SI \c_space_tl code }
  {
    \RenewDocumentCommand \SI { O { } m o > { \TrimSpaces } m }
      { \tl_if_eq:nnTF {#4} { & } { \num [ #1 ] {#2} #4 } { \lxs_quantity:nnnn {#1}{#2}{#3}{#4} } }
  }
% (`\SI{<0.7} &` has no unit: the token is the cell's end, 1703.09144)
\cs_new_protected:Npn \lxs_quantity:nnnn #1#2#3#4
  {
    \group_begin:
      \siunitx_unit_options_apply:n {#4}
      \keys_set:nn { siunitx } {#1}
      \IfNoValueTF {#3}
        { \siunitx_quantity:nn {#2} {#4} }
        { \lxs_math:n { \lx@wrap { \siunitx_quantity:nn { } {#3} \siunitx_quantity:nn {#2} {#4} } } }
    \group_end:
  }
\ExplSyntaxOff"#;

/// The unit forms version 2 read and version 3 refuses or mis-scans, each given version 2's reading in version 3's own data
/// (siunitx.sty:6893-6915 the scripts of a literal unit).
pub(super) const UNIT_FORMS: &str = r#"\ExplSyntaxOn
\msg_new:nnn { siunitx } { lx-version-2-unit } { #1~is~read~as~siunitx~version~2~read~it. }
% a script of a literal unit is the group after it, or one token with the groups it takes as arguments (`\text{n}_\text{eq}`);
% what follows the script is looked at before it is taken: siunitx takes a group there for one token and reads on for ever
% (`M_{\odot}{\rm pc}^{-3}`, `\s^{-1}{\mega\parsec}^{-1}`; 2110.11158, 1908.04790, 2210.03562, 2108.03853)
\cs_set_protected:Npn \__siunitx_unit_format_literal_super:nn #1
  { \__siunitx_unit_format_literal_add:n {#1} \lxs_script:Nw \lxs_super:n }
\cs_set_protected:Npn \__siunitx_unit_format_literal_sub:nn #1
  { \__siunitx_unit_format_literal_add:n {#1} \lxs_script:Nw \lxs_sub:n }
\cs_new_protected:Npn \lxs_super:n #1 { \tl_put_right:Nn \l__siunitx_unit_formatted_tl { ^ {#1} } }
\cs_new_protected:Npx \lxs_sub:n #1
  {
    \tl_put_right:Nx \exp_not:N \l__siunitx_unit_formatted_tl
      { \c__siunitx_unit_math_subscript_tl { \exp_not:N \exp_not:V \exp_not:N \l_siunitx_unit_font_tl { \exp_not:N \exp_not:n {#1} } } }
  }
% #1 what stores the script, #2 the rest of the unit
\cs_new_protected:Npn \lxs_script:Nw #1#2 \q_recursion_stop
  {
    \tl_if_head_is_group:nTF {#2} { \lxs_script_done:Nnw #1 }
      { \tl_if_head_is_N_type:nTF {#2} { \lxs_script_token:NN #1 } { \lxs_script_space:Nw #1 } }
    #2 \q_recursion_stop
  }
\use:x { \cs_new_protected:Npn \exp_not:N \lxs_script_space:Nw ##1 \c_space_tl } { \lxs_script:Nw #1 }
\cs_new_protected:Npn \lxs_script_token:NN #1#2
  {
    \quark_if_recursion_tail_stop:N #2
    \str_if_eq:nnTF {#2} { \protect } { \lxs_script_protected:NNN #1 #2 }
      { \exp_args:Nx \lxs_script_groups:nNnw { \lxs_arguments:N #2 } #1 {#2} }
  }
\cs_new_protected:Npn \lxs_script_protected:NNN #1#2#3
  { \exp_args:Nx \lxs_script_groups:nNnw { \lxs_arguments:N #3 } #1 { #2 #3 } }
% how many groups #1 takes: its parameters; `\text` is no macro while siunitx reads a literal unit (siunitx.sty:6808)
\cs_new:Npn \lxs_arguments:N #1 { \str_if_eq:nnTF {#1} { \text } { 1 } { \use:c { lx@six@arguments@of } #1 } }
% #1 groups still to take, #2 what stores the script, #3 the script so far, #4 the rest
\cs_new_protected:Npn \lxs_script_groups:nNnw #1#2#3#4 \q_recursion_stop
  {
    \bool_lazy_and:nnTF { \int_compare_p:nNn {#1} > { 0 } } { \tl_if_head_is_group_p:n {#4} }
      { \lxs_script_group:nNnn {#1} #2 {#3} } { \lxs_script_done:Nnw #2 {#3} }
    #4 \q_recursion_stop
  }
\cs_new_protected:Npn \lxs_script_group:nNnn #1#2#3#4
  { \exp_args:Nx \lxs_script_groups:nNnw { \int_eval:n { #1 - 1 } } #2 { #3 {#4} } }
\cs_new_protected:Npn \lxs_script_done:Nnw #1#2#3 \q_recursion_stop
  {
    #1 {#2}
    \tl_if_head_is_group:nT {#3}
      { \msg_info:nnn { siunitx } { lx-version-2-unit } { A~group~after~a~script~of~a~literal~unit } }
    \__siunitx_unit_format_literal_auxv:nw { } #3 \q_recursion_stop
  }
\cs_set_eq:Nc \__siunitx_unit_literal_power:nn { lx@six@literal@power }
% the parts of a parsed unit as version 2 read them. One that stands with no unit is dropped, a Warning by LaTeX (expl3's own
% only reaches the terminal): a power or `\per` at the end (`\meter\cubic`, `\metre\per`; siunitx.sty:7100 `dangling-part`)
\cs_new_protected:Npn \lxs_dropped:n #1
  { \PackageWarning { siunitx } { The~#1~part~has~no~unit~and~is~dropped,~as~siunitx~version~2~read~it } }
\cs_generate_variant:Nn \prop_if_in:NnT { Nx }
\cs_generate_variant:Nn \prop_remove:Nn { Nx }
\cs_generate_variant:Nn \prop_put:Nnn { Nxn }
\cs_new_eq:NN \lxs_parse_finalise: \__siunitx_unit_parse_finalise:
\cs_set_protected:Npn \__siunitx_unit_parse_finalise:
  {
    \prop_if_in:NxT \l__siunitx_unit_parsed_prop { prefix - \int_eval:n { \l__siunitx_unit_position_int + 1 } }
      {
        \msg_info:nn { siunitx } { lx-prefix-alone }
        \lxs_parse_unit:Nn \q_nil { }
        \__siunitx_unit_parse_finalise:n { \l__siunitx_unit_position_int }
      }
    \clist_map_inline:nn { per , power }
      {
        \prop_if_in:NxT \l__siunitx_unit_parsed_prop { ##1 - \int_eval:n { \l__siunitx_unit_position_int + 1 } }
          {
            \lxs_dropped:n {##1}
            \prop_remove:Nx \l__siunitx_unit_parsed_prop { ##1 - \int_eval:n { \l__siunitx_unit_position_int + 1 } }
          }
      }
    \lxs_parse_finalise:
  }
% a power under `\per` is negated by l3fp (siunitx.sty:7076), which reads numbers alone; one of letters (`\kelvin\tothe{n}`) takes
% version 2's minus sign, or loses its own (siunitx-v2.sty:4972-4988; 2203.04626, 2203.04701). `\__siunitx_unit_parse_power:nnN`
% puts this in for the rest of the unit, read in a group (siunitx.sty:6770)
\tl_new:N \l_lxs_power_tl
\tl_new:N \l_lxs_power_key_tl
\int_new:N \l_lxs_depth_int
\bool_new:N \l_lxs_first_bool
\bool_new:N \l_lxs_sum_bool
\cs_new_eq:NN \lxs_parse_finalise:n \__siunitx_unit_parse_finalise:n
\cs_new_protected:Npn \lxs_finalise_written_power:n #1
  {
    \tl_set:Nx \l__siunitx_unit_tmp_tl { per- #1 }
    \prop_if_in:NVT \l__siunitx_unit_parsed_prop \l__siunitx_unit_tmp_tl
      {
        \tl_set:Nx \l_lxs_power_key_tl { power- #1 }
        \prop_get:NVNT \l__siunitx_unit_parsed_prop \l_lxs_power_key_tl \l_lxs_power_tl
          {
            \tl_if_single:NT \l_lxs_power_tl
              {
                \exp_args:NV \tl_if_head_is_group:nT \l_lxs_power_tl
                  { \tl_set:Nx \l_lxs_power_tl { \exp_after:wN \exp_not:n \l_lxs_power_tl } }
              }
            \lxs_if_calculates:NF \l_lxs_power_tl { \lxs_negate_power: }
          }
      }
    \lxs_parse_finalise:n {#1}
  }
\cs_new_protected:Npn \lxs_negate_power:
  {
    \prop_remove:NV \l__siunitx_unit_parsed_prop \l__siunitx_unit_tmp_tl
    \lxs_find_sum:
    \bool_if:NF \l_lxs_sum_bool
      {
        \exp_args:NV \tl_if_head_eq_charcode:nNTF \l_lxs_power_tl -
          { \tl_set:Nx \l_lxs_power_tl { \tl_tail:N \l_lxs_power_tl } }
          { \exp_args:NV \tl_if_head_eq_charcode:nNTF \l_lxs_n_tl - { \bool_set_true:N \l_lxs_sum_bool } { \tl_put_left:Nn \l_lxs_power_tl { - } } }
      }
    \bool_if:NT \l_lxs_sum_bool { \tl_put_left:Nn \l_lxs_power_tl { - ( } \tl_put_right:Nn \l_lxs_power_tl { ) } }
    \prop_put:NVV \l__siunitx_unit_parsed_prop \l_lxs_power_key_tl \l_lxs_power_tl
  }
% whether the power, as `\lxs_if_calculates:N` expanded it, has a sign after its first token, outside braces and brackets; it then
% gets brackets, −(n−1). These are ours: version 2 cuts the power at its minus sign
\cs_new_protected:Npn \lxs_find_sum:
  {
    \bool_set_false:N \l_lxs_sum_bool
    \bool_set_true:N \l_lxs_first_bool
    \int_zero:N \l_lxs_depth_int
    \tl_map_inline:Nn \l_lxs_n_tl
      {
        \str_case:nn {##1}
          {
            { ( } { \int_incr:N \l_lxs_depth_int } { [ } { \int_incr:N \l_lxs_depth_int }
            { ) } { \int_decr:N \l_lxs_depth_int } { ] } { \int_decr:N \l_lxs_depth_int }
            { + } { \lxs_found_sign: } { - } { \lxs_found_sign: } { \pm } { \lxs_found_sign: } { \mp } { \lxs_found_sign: }
          }
        \bool_set_false:N \l_lxs_first_bool
      }
  }
\cs_new_protected:Npn \lxs_found_sign:
  { \bool_lazy_or:nnF { \l_lxs_first_bool } { \int_compare_p:nNn \l_lxs_depth_int > 0 } { \bool_set_true:N \l_lxs_sum_bool } }
% whether #1 is digits, signs and count registers, its macros expanded; a unit's name is not (`\tothe{\pm 1}`): it loops in an `\edef`
\prg_new_protected_conditional:Npnn \lxs_if_calculates:N #1 { F }
  {
    \group_begin:
      \seq_map_inline:Nn \l_siunitx_unit_symbolic_seq { \cs_set_eq:NN ##1 \scan_stop: }
      \use:c { protected@edef } \l_lxs_n_tl {#1}
    \exp_args:NNNV \group_end: \tl_set:Nn \l_lxs_n_tl \l_lxs_n_tl
    \bool_set:Nn \l_lxs_reads_bool { ! \tl_if_blank_p:V \l_lxs_n_tl }
    \tl_map_inline:Nn \l_lxs_n_tl
      {
        \str_if_in:nnF { 0123456789.+-*/() } {##1}
          {
            \bool_lazy_and:nnF { \tl_if_single_token_p:n {##1} } { \token_if_int_register_p:N ##1 }
              { \tl_map_break:n { \bool_set_false:N \l_lxs_reads_bool } }
          }
      }
    \bool_if:NTF \l_lxs_reads_bool { \prg_return_true: } { \prg_return_false: }
  }
% a power written after a prefix and before its unit is that unit's (`\milli\squared\metre` is mm²); before any unit or
% prefix it is dropped (`\squared\metre`; siunitx.sty:7005 `part-before-unit`)
\cs_new_eq:NN \lxs_parse_power:nnN \__siunitx_unit_parse_power:nnN
\cs_set_protected:Npn \__siunitx_unit_parse_power:nnN #1#2#3
  {
    \str_case:nnF {#2} { { 2 } { } { 3 } { } } { \cs_set_eq:NN \__siunitx_unit_parse_finalise:n \lxs_finalise_written_power:n }
    \bool_lazy_or:nnTF {#3} { \int_compare_p:nNn { \l__siunitx_unit_position_int } > { 0 } }
      { \lxs_parse_power:nnN {#1} {#2} #3 }
      {
        \prop_if_in:NnTF \l__siunitx_unit_parsed_prop { prefix-1 }
          {
            \msg_info:nnx { siunitx } { lx-version-2-unit } { The~power~\token_to_str:N #1 \c_space_tl before~its~unit }
            \__siunitx_unit_parse_add:nnnn { power } { 1 } {#1} {#2}
          }
          { \lxs_dropped:n { power~(\token_to_str:N #1) } }
      }
  }
% a power, qualifier, special or `\per` given twice is the later one (`\per\per\metre`, `\metre\squared\cubed`); a prefix given
% twice is an Error in version 2 too (`\milli\kilo\metre`), and a unit or `\gram` cannot be (siunitx.sty:6966 `duplicate-part`)
\cs_new_eq:NN \lxs_parse_add:nnnn \__siunitx_unit_parse_add:nnnn
\cs_set_protected:Npn \__siunitx_unit_parse_add:nnnn #1#2#3#4
  {
    \str_case:nnTF {#1} { { power } { } { qualifier } { } { special } { } { per } { } }
      {
        \prop_if_in:NxT \l__siunitx_unit_parsed_prop { #1 - #2 }
          { \msg_info:nnx { siunitx } { lx-version-2-unit } { The~second~#1~part~(\token_to_str:N #3)~of~a~unit } }
        \prop_put:Nxn \l__siunitx_unit_parsed_prop { #1 - #2 } {#4}
      }
      { \lxs_parse_add:nnnn {#1} {#2} {#3} {#4} }
  }
\ExplSyntaxOff"#;
