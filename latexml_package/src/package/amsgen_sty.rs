use crate::prelude::*;
LoadDefinitions!({
  // amsgen.sty:27-38, its `\meaning#2` half only (Perl amsgen.sty.ltxml:19 is a plain `\let`): a target that holds the
  // primitive already is left alone, so a second load of amsmath cannot save amsmath's own `\overline` (1106.4983).
  // The `\meaning#1` check and its Error stay out: `\eqno`, `\leqno` are macros here (amsmath-iop.sty, 0706.4029).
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
  // amsgen.sty:63, on `\new@ifnextchar`: no space is skipped before the star, and the `&` after a `\\ ` is not read
  // (2603.14649's `align`, whose `\\` is an `\@ifstar`). Perl keeps the kernel's (KNOWN_PERL_ERRORS 1737), as we do
  // where only a binding loads amsgen (amsthm, llncs, xy: `amsmath_sty::require_ams_package_beyond_original`).
  if !is_defined("\\lx@kernel@ifstar") {
    Let!("\\lx@kernel@ifstar", "\\@ifstar");
  }
  // One expansion step, as the kernel's (Perl latex_constructs.pool.ltxml:5663): an `S` cell expands what it reads, a
  // longtable's `\caption` in it (1811.02197). amsgen's two `\def`s take one `#` of each `##`, the star's branch both.
  DefMacro!("\\lx@amsgen@ifstar {}{}", sub[(if_star, if_not)] {
    let next = read_token()?;
    if let Some(next) = &next {
      let_i(&T_CS!("\\@let@token"), next, None);
    }
    let stored = |branch: Tokens| Ok::<_, Error>(branch.pack_parameters()?.substitute_parameters(&[]));
    if next == Some(T_OTHER!("*")) {
      return stored(stored(if_star)?);
    }
    let mut result = stored(if_not)?.unlist();
    if let Some(next) = next {
      retract_scanned_brace(&next);
      result.push(next);
    }
    Ok(Tokens::new(result))
  }, peeks_by_futurelet => true);
  TeX!(r"\def\@ifstar{\ltx@ifpackageloaded{amsgen}\lx@amsgen@ifstar\lx@kernel@ifstar}");
  DefRegister!("\\ex@" => Dimension::from_str("1pt")?);
  // Just fake it...
  // Hmm.... how should we detect whether there"\s already punctuation?
  DefMacro!("\\@addpunct{}", "#1");

  DefMacro!(
    "\\mathhexbox{}{}{}",
    r###"\text{$\m@th\mathchar"#1#2#3$}"###
  );
});
