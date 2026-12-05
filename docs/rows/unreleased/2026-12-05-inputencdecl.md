## Rows

- v0.8.2:
  - C0CATCODE — our LaTeX format keeps catcodes 1-31 (but tab, ^^J, ^^M) at 12 where latex.ltx:22184-22189 makes them
    13, so a C0 byte in a document without inputenc prints as its OT1 glyph (`^^H` → Φ) with no diagnostic, where
    pdflatex errs and drops it; `\DeclareUnicodeCharacter` therefore counts a C0 control of catcode 12 as active
    (KPE #1386's interim exception, RED `unicode-catcodes/declare_unicode_c0_made_other_errs_red`). Fix: the format's
    catcodes as latex.ltx sets them, with its own A/B (dropped glyphs, new Errors, a dump change); OD #1137 names it.
    Probes `scratch_revINPUTENCDECL/pr/p16_c0_noraw.tex`, `p9`, `p10`; 1
  - DECLUNIGROUP — `{\DeclareUnicodeCharacter{0008}{X}}` then `A^^HB` gives 1 Error and "AB" (ours and Perl, whose
    `DefMacroI` is local, latex_constructs.pool.ltxml:5885); pdflatex 0 errors, "AXB" (utf8.def:217-220 `\gdef`).
    PERL-ORIGIN; repro `scratch_rcUNICTRL3/rep/group.tex`; 1

## Notes

- DELNULCAT: after `[utf8]{inputenc}` our `\catcode127` is 13 and `\catcode0` 12 (pdflatex 15 both): `{007F}` declares.
- UNIHEXLOWER: `\DeclareUnicodeCharacter{007a}{y}` is accepted; TeX's `"007a` stops at `a` and errs.
- NODUMPT1DECL: NODUMP, `\UseRawInputEncoding`, `[T1]{fontenc}`, `\DeclareUnicodeCharacter{2212}{-}`: 0 errors,
  "2212-" dropped (dump 1 Error, pdflatex 2); suspect t1enc_def.rs's `\providecommand`.
- NODUMPUNDEF: NODUMP leaves `\LoadFontDefinitionFile` and `\pickup@font` undefined (base the same).
- CAT15TEXT: catcode 15 reads as other (mouth.rs:1667, Perl Mouth.pm:282); pdflatex errs "invalid character", drops it.
- LATIN1DECL: under the UTF-8 mouth a top-level `{00E9}{Y}` is ignored (the Latin-1 invariant of sect08); pdflatex "AY".
