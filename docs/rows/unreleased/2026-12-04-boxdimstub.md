## Notes

- BOXRESIZESTARREVERT: `\resizebox*`'s reversion drops its star, so the reverted box scales the height alone (Perl the
  same).
- BOXADJUSTWIDTH: adjustbox ignores `width=2\width` (its binding's own gap).
- BOXFALLBACKREDEF: a Fallback or Borrowed name stays refused after a group-local redefinition
  (`{\def\abst{}}\newcommand{\abst}{A}` under OmniBus); this batch fixes the `Stub` case only.
- BOXRENEWUNDEF: `\renewcommand` of an undefined name never errs, and `\newcommand` of a defined one gives an Info
  where LaTeX errs; Perl the same.
