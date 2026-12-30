use crate::prelude::*;
LoadDefinitions!({
  // Perl amsgen.sty.ltxml:19. amsgen.sty:27-38 saves a primitive only while `\meaning` gives its own name, else
  // "Unable to properly define \@@atop; primitive \atop no longer primitive"; the kernel's `\over` family and
  // `\overline` read so (tex_debugging.rs, KNOWN_PERL_ERRORS #985), but not every name a raw file saves: amsmath-iop.sty
  // (0706.4029's) saves `\eqno` and `\leqno`, macros here, primitives in pdflatex (2 false errors with the check). So
  // the plain `\let` stays; amsmath's `\binom` no longer reads `\@@atop` (amsmath_sty.rs). SYNC_STATUS 77q.
  // amsgen.sty:33-34: a name that holds the primitive already is left alone, so a second load of amsmath (a class
  // binding's, then the document's: 1106.4983) does not save amsmath's own `\overline` as its primitive: a loop.
  DefMacro!(
    "\\@saveprimitive{}{}",
    r"\begingroup\escapechar`\\\relax\edef\@tempa{\string#1}\edef\@tempb{\meaning#2}\expandafter\endgroup\ifx\@tempa\@tempb\else\let#2#1\fi"
  );

  Let!("\\@xp", "\\expandafter");
  Let!("\\@nx", "\\noexpand");
  DefRegister!("\\@emptytoks" => Tokens!());
  DefMacro!("\\@ifempty {}", r"\@xifempty#1@@..\@nil");
  TeX!(
    r"
  \def\@oparg#1[#2]{\@ifnextchar[{#1}{#1[#2]}}
  \long\def\@ifempty#1{\@xifempty#1@@..\@nil}
  \long\def\@xifempty#1#2@#3#4#5\@nil{%
    \ifx#3#4\@xp\@firstoftwo\else\@xp\@secondoftwo\fi}
  \long\def\@ifnotempty#1{\@ifempty{#1}{}}"
  );

  DefMacro!("\\FN@", "\\futurelet\\@let@token");
  DefMacro!("\\DN@", "\\def\\next@");
  // amsgen.sty:49 `\def\RIfM@{\relax\ifmmode}`; Perl's `\RifM@` (amsgen.sty.ltxml:35) misspells it and stays for code
  // written against Perl. Without it, theorem.sty or a document calling `\RIfM@` erred undefined (1701.06055).
  // KNOWN_PERL_ERRORS #1324.
  DefMacro!("\\RifM@", "\\relax\\ifmmode");
  DefMacro!("\\RIfM@", "\\relax\\ifmmode");
  DefMacro!("\\setboxz@h", "\\setbox\\z@\\hbox");
  DefMacro!("\\wdz@", "\\wd\\z@");
  DefMacro!("\\boxz@", "\\box\\z@");
  DefMacro!("\\relaxnext@", "\\let\\@let@token\\relax");

  // Perl (amsgen.sty.ltxml:42 "Do we need to worry about the skip space
  // issues...?") Lets this to `\@ifnextchar`, which SKIPS spaces; the real
  // `\new@ifnextchar` (amsgen.sty:54-62) does not — that is its whole point.
  // bibleref.sty:969 `\bibleverse{Psalm} (Einzahl)` then took the `(` after
  // the space as its `(chapter:verse)` opener and `\@bibleverse(#1:` scanned
  // to the end of the document (en/de-bibleref-german, 12 `Until::` misses
  // each, sweep 28). KNOWN_PERL_ERRORS #113. Guard:
  // `perfect_kernel_batch51::new_ifnextchar_keeps_space`.
  TeX!(
    r"
  \long\def\new@ifnextchar#1#2#3{%
    \let\reserved@d= #1%
    \def\reserved@a{#2}\def\reserved@b{#3}%
    \futurelet\@let@token\new@ifnch
  }
  \def\new@ifnch{%
    \ifx\@let@token\reserved@d \let\reserved@b\reserved@a \fi
    \reserved@b
  }"
  );
  // \@ifstar already in LaTeX.pool
  DefRegister!("\\ex@" => Dimension::from_str("1pt")?);
  // Just fake it...
  // Hmm.... how should we detect whether there"\s already punctuation?
  DefMacro!("\\@addpunct{}", "#1");

  DefMacro!(
    "\\mathhexbox{}{}{}",
    r###"\text{$\m@th\mathchar"#1#2#3$}"###
  );
});
