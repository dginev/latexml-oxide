## Rows

Residuals of ISSUE1328 (apxproof's `\section` wrapper and its appendix's declared characters); each is the same on MAIN1337
unless the row says otherwise.
Probes pdflatex 0 `!`; apxproof is loaded by 20 of 35,942 census papers (16 with deferred proofs), so LONG_TAIL.

LONG_TAIL:

  - APXBIBUNITEMPTY — [binding] apxproof's default `bibliography=separate` (apxproof.sty:69-71, :533-557) opens a
    `bibunit` around the appendix; an empty one prints an `ltx:bibliography` titled "References for the Appendix"
    (bibunits_sty.rs `\putbib` → `\lx@bibliography`), a heading the PDF lacks. Perl-origin (bibunits.sty.ltxml:78 the
    same); minimal: `apxproof_section_wrapper.tex` (repro package-bindings); 1
  - APXBIBWRAP — [binding] apxproof's `\bibliography` wrapper (apxproof.sty:518-523, `\defaultbibliography` then the
    kernel's) is refused by the kernel's lock: a citation made only in a deferred proof is listed in the main
    References, where pdflatex lists it under the appendix's own. Minimal: `\usepackage{apxproof}`
    `\newtheoremrep{theorem}{Theorem}`, `\cite{knuth}` in the body, `\cite{lamport}` in a `theoremrep`'s `proof`,
    `\bibliographystyle{plain}\bibliography{refs}`; 1
  - APXBYTEMATH — [mouth] under the pdfTeX byte mouth (CJKutf8) a declared character in apxproof's appendix math reads
    back as its first byte: `\usepackage{CJKutf8}\usepackage{amssymb}\DeclareUnicodeCharacter{1D54D}{\ensuremath{\mathbf{V}}}`
    `\usepackage{apxproof}`, then `\begin{toappendix}Appendix $(𝕍,a)$ and 𝕍 → x.\end{toappendix}` gives `(ð,a)` and a raw
    "𝕍", pdflatex "(V, a) and V → x" (0 `!`). MAIN1337, ISSUE1328 r1, r3 and the fix the same (the file's loop covers the
    bytes). RED repro package-bindings/apxproof_appendix_byte_mouth_math_red; 1
  - APXOWNAPPENDIX — [binding] a paper's own `\appendix` before apxproof's: pdflatex restarts the letters ("A Author
    appendix", then "A Proofs for Section 1 (Intro)": apxproof's `\appendix` at `\@enddocumenthook` resets the counter),
    ours continues them (B: the first `\appendix` lets `\@appendix` to `\relax`, latex_constructs.pool.ltxml:707). Minimal:
    `\section{Intro}` + a `lemmarep` with its proof + `\appendix\section{Author appendix}`. The restored headings are
    `ltx:section`s (`\axp@oldsection` holds the pre-`\appendix` binding), so after the author's `ltx:appendix` they open
    INSIDE it and render as `<h3>` subsections, where the PDF prints peers: 2502.18805's B-G "Proofs for Section N" sit
    under "Appendix A Related Work: Extended Discussion" (letters and titles as its PDF). MAIN1325 had no apxproof
    heading to letter or nest; 1
  - APXRESTATEPAREN — [binding] a restated theorem in the appendix reads "Theorem (1)." where pdflatex prints "Theorem
    1." (the `.axp`'s `\patchcmd{\thmhead}` is a no-op under amsthm_sty.rs); every guard of
    `perfect_kernel_batchissue1328` shows it; 1
  - APXSECREDEF — [kernel lock] a `\section` REPLACED after apxproof (the document's
    `\renewcommand\section{\@startsection{section}{1}{\z@}{-3ex}{2ex}{\normalfont\large\bfseries}}`, or
    `\usepackage{sectsty}\sectionfont{\large}`, sectsty.sty:310/:343) is refused by the kernel's lock, so the re-issued
    wrapper survives and the appendix gets a "Proofs for Section 1 (A section)" heading pdflatex does not print (TeX: the
    later definition wins, `\axp@sectitle` stays empty). A wrapping redefinition via `\let` passes (State.pm:380-384).
    0 of the 966 cortex papers loading apxproof replace `\section` after it (REV_ISSUE1328 census). Fix options: drop
    `\section`'s lock after the re-issue (an OD entry), or leave; 1
  - APXSTARLABEL — [post] a `\label` after `\section*` (the wrapper's `\label{axp@sii}`, apxproof.sty:487) names the
    unnumbered section, so "Proofs for Section Unnumbered (Unnumbered)" where pdflatex refers to the counter's last
    value, "Proofs for Section 1 (Unnumbered)" (MAIN1325 had no heading). Repro
    package-bindings/apxproof_section_wrapper_starred_short; 1
  - CJKENDSPACE — [binding, CJK] under CJKutf8 the space after `\end{CJK}` is lost and a block mixing CJK and Latin text
    splits into two paragraphs ("定理café", "Appendix" | "附录café – x.") where pdflatex keeps "定理 café" and one line (repro
    `package-bindings/apxproof_appendix_cjkutf8_text.tex`, the same in the body: "Body" | "中文café."); the same on MAIN1337; 1
  - CODEPOINTCASE — [kernel] the l3text case pipeline over code points (expl3-code.tex:35897-35927 byte collection,
    :36632-36640 a kept character's code point, :36693 `\DeclareUppercaseMapping` fed back, :37019 the `el` locale, a sound
    "set up" test), absorbing CASELOCALE (`\foreignlanguage{greek}{\MakeUppercase{άλφα βήτα}}` under babel greek: pdflatex
    "ΑΛΦΑ ΒΗΤΑ"), CASEMAPDECL (`\DeclareUppercaseMapping` a no-op, sect08.rs: textalpha `\MakeUppercase{ΐ}`) and the
    `ǵ` case (`\DeclareUnicodeCharacter{01F5}{\'g}` `\MakeUppercase{ǵ x}`: pdflatex and MAIN1337 "Ǵ X", ISSUE1328 r3's
    code-point path "ǵ X"). Only needed once a declared character is protected (row DECLCHARPROT); MAIN1337 cases the
    declaration's expansion; 1
  - DECLCHARPROT — [kernel] a `\DeclareUnicodeCharacter` character from U+0080 is a plain macro, so `\edef`/`\write`
    expand it where pdfTeX keeps it (utf8.def:180-188 protects the lead bytes; KNOWN_PERL_ERRORS #1451, its trigger).
    Fix as its own PR (ISSUE1328 r2/r3, option D): the character `\protected`, `\ensuremath` robust as Perl
    (latex_constructs.pool.ltxml:2083), hyperref's `pdf_string` keeping the character, the case changer expanding the
    declaration as MAIN1337 does (no code-point path; `\if` must then expand a protected macro, tex.web §506). Needs
    Greek (textalpha, babel-greek), T2A, `\DeclareUnicodeCharacter`/newunicodechar, hyperref `pdftitle` and CJKutf8 A/B
    slices; 1
  - EIGHTBITLOOP — [kernel] a package's `\catcode 128..255 = 12` loop misses the native mouth's active characters
    above U+00FF, so its verbatim write expands them; apxproof_sty.rs compensates for apxproof alone (issue 1328). A
    kernel rule (the `\catcode` setter marks the UTF-8 lead bytes a file de-activates, as `utf8_c1_catcode_key`,
    tex_character.rs; the mouth consults the mark, under UTF-8 input only) would cover the 8 siblings: filecontentsdef,
    filecontents, tkzexample, pdfx, commedit, listout, dvdcoll, sesamanuel. Hot path on every active non-ASCII character:
    a perf check and a wide A/B; 1
  - SECWRAPLOCK — [kernel] packages that keep and wrap `\section` the way apxproof did (`\let\X\section`, then
    `\def\section{…\X…}`) are refused by the kernel's lock on `\section` while their file is read (Perl too): minitoc
    (80 census papers), hypbmsec (6), chet (2), accessibility (2), phfnote (1), not checked one by one. A rule over a
    file's wrapper that calls the binding it kept (rather than a binding each) would cover them; 1
  - TITLESEARCHLETTER — [kernel] `\MakeTitlecase`'s search ends at the first character, not at the first Unicode-L
    letter, and does not stop at the first space (`\text_titlecase_first:n`, expl3-code.tex:36842-36863, :36428-36429):
    `\MakeTitlecase{(abc) def}` "(abc) def" and `\MakeTitlecase{° abc}` "° Abc" (MAIN1337), pdflatex "(Abc) def" and
    "° abc" (0 `!`); `°abc def` is already right. Its own small PR (ISSUE1328 r3's letter test and space break); 1

## Closes

  - 2411.16612's apxproof headings (R12, in OPEN_ROWS.md "78s residuals", digest REF-25; issue 1328): apxproof's
    `\section` wrapper (apxproof.sty:476-477) is re-issued from apxproof_sty.rs in the deferring branch, so the appendix
    titles each group "Proofs for Section N (title)" (2411.16612: 5 "Supplemental Material for Section N" sections;
    2502.18805: B-G "Proofs for Section N", letters and titles as its PDF, nested under its own appendix — row
    APXOWNAPPENDIX); KNOWN_PERL_ERRORS #1448; guards
    `perfect_kernel_batchissue1328`
  - apxproof's appendix keeps declared Unicode characters (issue 1328; 2504.12846, 2410.10627, 2410.10643, 2507.18238:
    0 `{}ensuremath`/`{}makebox` garbles; MAIN1337 0/161/9/58): apxproof_sty.rs extends `\axp@unactivateeightbit`
    (apxproof.sty:215-226) to the active characters above U+00FF, so the `.axp` holds the character as pdfTeX's does;
    a deferred proof with `α` = `\ifmmode…` no longer errs (3 Errors and its body lost on MAIN1337); KNOWN_PERL_ERRORS
    #1451; guards `perfect_kernel_batchissue1328::{apxproof_appendix_keeps_declared_unicode_characters,
    apxproof_deferred_proof_keeps_declared_characters, apxproof_wrapper_ends_with_the_block,
    apxproof_cjkutf8_appendix_text_unchanged}`
