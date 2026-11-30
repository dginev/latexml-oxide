// A macro whose body defines a macro with an unbalanced expansion (unbalanced_definition_keeps_text_before.tex). The body is
// a Tokens list, as in lxubd.sty.ltxml: Perl checks the balance of a Tokens expansion only (Expandable.pm:34); a string body
// is packed unchecked.
DefMacro("\\lxubd", || { DefMacroI("\\lxubdx", (), Tokens([T_BEGIN()])); "X" });
