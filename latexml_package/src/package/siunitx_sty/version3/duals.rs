//! The formula shapes the hooks write: content first, siunitx's ink as the presentation, sharing its pieces
//! (`\lx@xmarg`, `\lx@xmref`), as Perl's formatters do (siunitx.sty.ltxml:462-751).

pub(super) const DUALS: &str = r#"\ExplSyntaxOn
\int_new:N \l_lxs_a_int \int_new:N \l_lxs_b_int
\tl_new:N \l_lxs_c_tl \tl_new:N \l_lxs_p_tl \tl_new:N \l_lxs_o_tl
\cs_new_protected:Npn \lxs_times:n #1
  {
    \tl_if_blank:nTF {#1} { \lx@InvisibleTimes }
      { \lx@wrap [ role=MULOP,meaning=times ] { \str_if_in:nnTF { \, \  \; \: \! ~ \quad \nobreakspace \space
          \thinspace } {#1} { \text {#1} } { #1 } } }
  }
\cs_new_protected:Npn \lxs_divide:n #1 { \lx@wrap [ role=MULOP,meaning=divide ] { #1 } }
% #1 operator, #2 open, #3 close, #4 items
\cs_new_protected:Npn \lxs_infix:nnnn #1#2#3#4
  {
    \int_compare:nNnTF { \tl_count:n {#4} } < 2 { #2 \use:n #4 #3 }
      {
        \int_gincr:c { c@@lx@xmarg } \int_set_eq:Nc \l_lxs_a_int { c@@lx@xmarg }
        \tl_set:Nx \l_lxs_o_tl { \exp_not:N \lx@xmarg { \int_use:N \l_lxs_a_int } { \exp_not:n {#1} } }
        \tl_set:Nx \l_lxs_c_tl { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:N \l_lxs_a_int } } }
        \tl_clear:N \l_lxs_p_tl \tl_set:Nn \l_lxs_d_tl { }
        \tl_map_inline:nn {#4}
          {
            \int_gincr:c { c@@lx@xmarg }
            \tl_put_right:Nx \l_lxs_d_tl { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } } }
            \tl_if_empty:NF \l_lxs_p_tl { \tl_put_right:NV \l_lxs_p_tl \l_lxs_o_tl }
            \tl_put_right:Nx \l_lxs_p_tl { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {##1} } }
          }
        \use:x
          {
            \exp_not:N \lx@dual [ revert_as=presentation ]
              { \exp_not:N \lx@apply { \exp_not:V \l_lxs_c_tl } { \exp_not:V \l_lxs_d_tl } }
              { \exp_not:N \lx@wrap { \exp_not:n {#2} \exp_not:V \l_lxs_p_tl \exp_not:n {#3} } }
          }
      }
  }
\tl_new:N \l_lxs_d_tl
\cs_generate_variant:Nn \lxs_infix:nnnn { nnnV , nnnx }
% #1 meaning, #2 ink: a number
\cs_new_protected:Npn \lxs_num:nn #1#2 { \lx@dual [ revert_as=presentation ] { \lx@symbol [ role=NUMBER,meaning={#1} ]
    { } } { \lx@wrap {#2} } }
\cs_new_protected:Npn \lxs_compact:nn #1#2
  {
    \int_gincr:c { c@@lx@xmarg } \int_set_eq:Nc \l_lxs_a_int { c@@lx@xmarg } \int_gincr:c { c@@lx@xmarg }
    \use:x
      {
        \exp_not:N \lx@dual [ revert_as=presentation ]
          { \exp_not:N \lx@apply { \exp_not:N \lx@symbol [ meaning=plus-or-minus ] { } }
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:N \l_lxs_a_int } } \exp_not:N \lx@wrap {
                  \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } } } }
          { \exp_not:N \lx@wrap { \exp_not:N \lx@xmarg { \int_use:N \l_lxs_a_int } { \exp_not:n {#1} }
              \exp_not:N \lx@wrap [ role=POSTFIX ]
                { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {#2} } } } }
      }
  }
% #1 operator meaning, #2 value (its own ink), #3 the other contents, #4 ink after the value: 1.23(4), 1.2^{+1}_{-2}
\cs_new_protected:Npn \lxs_uncert:nnnn #1#2#3#4
  {
    \int_gincr:c { c@@lx@xmarg }
    \use:x
      {
        \exp_not:N \lx@dual [ revert_as=presentation ]
          { \exp_not:N \lx@apply { \exp_not:N \lx@symbol [ meaning=#1 ] { } }
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } }
                \tl_map_function:nN {#3} \lxs_symbol:n } }
          { \exp_not:N \lx@wrap { \exp_not:N \lxs_ink:nn { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } {
              \exp_not:n {#2} } } { \exp_not:n {#4} } } }
      }
  }
% #1 T: the word is a subscript; #2 an uncertainty, #3 the word that names it, #4 the word's ink: `0.3 (sys)`
\cs_new_protected:Npn \lxs_annotated:nnnn #1#2#3#4
  {
    \int_gincr:c { c@@lx@xmarg }
    \use:x
      {
        \exp_not:N \lx@dual [ revert_as=presentation ]
          { \exp_not:N \lx@apply { \exp_not:N \lx@symbol [ meaning=annotated ] { } }
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmref { \int_use:c { c@@lx@xmarg } } }
                \exp_not:N \lx@symbol [ meaning={#3} ] { } } }
          {
            \tl_if_blank:nTF {#1}
              { \exp_not:N \lx@wrap { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {#2} }
                  \exp_not:N \lx@wrap [ role=POSTFIX ] { \exp_not:n {#4} } } }
              { \exp_not:N \lx@subscript { \exp_not:N \lx@xmarg { \int_use:c { c@@lx@xmarg } } { \exp_not:n {#2} } }
                  { \exp_not:n {#4} } }
          }
      }
  }
\cs_new:Npn \lxs_symbol:n #1 { \exp_not:N \lx@symbol [ role=NUMBER,meaning={#1} ] { } }
\ExplSyntaxOff"#;
