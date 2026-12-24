use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: supertabular.sty.ltxml

  DefPrimitive!("\\@supertabular@bindings [Dimension] AlignmentTemplate", sub[(width, template)] {
    // tabular_bindings is now in latex_constructs, re-exported via prelude
    let mut props = SymHashMap::default();
    props.insert("guess_headers", Stored::Bool(false));
    let mut xml_attrs = HashMap::default();
    if width.value_of() != 0 {
      xml_attrs.insert(s!("width"), width.to_attribute());
    }
    tabular_bindings(template, props, xml_attrs)?;
    Ok(())
  });

  // Environment \begin{supertabular}[pos]{pattern} ... \end{supertabular}. Every variant reads
  // a `[pos]` it does not use (supertabular.sty:352-400); Perl's (L24, :40, :60, :70) read none, so the
  // `[t]` became the column template (KPE #371).
  DefMacro!("\\supertabular[]{}",
    r"\@supertabular@start\@supertabular@bindings{#2}\@@supertabular{#2}\lx@begin@alignment\@supertabular@head");
  DefMacro!("\\endsupertabular",
    r"\@supertabular@tail\lx@end@alignment\@end@tabular\@supertabular@finish");

  DefConstructor!("\\@@supertabular Undigested DigestedBody",
    "#2",
    reversion => r"\begin{supertabular}{#1}#2\end{supertabular}",
    before_digest => { bgroup(); },
    mode => "restricted_horizontal");

  // Environment \begin{supertabular*}{width}{pattern} ... \end{supertabular*}
  DefMacro!("\\csname supertabular*\\endcsname {Dimension}[]{}",
    r"\@supertabular@start\@supertabular@bindings[#1]{#3}\@@supertabular@{#1}{#3}\lx@begin@alignment\@supertabular@head");
  DefMacro!("\\csname endsupertabular*\\endcsname",
    r"\@supertabular@tail\lx@end@alignment\@end@tabular\@supertabular@finish");

  DefConstructor!("\\@@supertabular@ {Dimension} Undigested DigestedBody",
    "#3",
    reversion => r"\begin{supertabular*}{#1}{#2}#3\end{supertabular*}",
    before_digest => { bgroup(); },
    mode => "restricted_horizontal");

  // mpsupertabular variants
  DefMacro!("\\mpsupertabular[]{}",
    r"\@supertabular@start\@supertabular@bindings{#2}\@@supertabular{#2}\lx@begin@alignment\@supertabular@head");
  DefMacro!("\\endmpsupertabular",
    r"\@supertabular@tail\lx@end@alignment\@end@tabular\@supertabular@finish");

  DefMacro!("\\csname mpsupertabular*\\endcsname {Dimension}[]{}",
    r"\@supertabular@start\@supertabular@bindings[#1]{#3}\@@supertabular@{#1}{#3}\lx@begin@alignment\@supertabular@head");
  DefMacro!("\\csname endmpsupertabular*\\endcsname",
    r"\@supertabular@tail\lx@end@alignment\@end@tabular\@supertabular@finish");

  // ======================================================================
  // Table headings/footers: store tokens for later replay via .into()

  DefPrimitive!("\\tablehead{}", sub[(tokens)] {
    assign_value("SUPERTABULAR_HEAD", Stored::Tokens(tokens), Some(Scope::Global));
    Ok(())
  });
  DefPrimitive!("\\tablefirsthead{}", sub[(tokens)] {
    assign_value("SUPERTABULAR_FIRSTHEAD", Stored::Tokens(tokens), Some(Scope::Global));
    Ok(())
  });
  DefPrimitive!("\\tabletail{}", sub[(tokens)] {
    assign_value("SUPERTABULAR_TAIL", Stored::Tokens(tokens), Some(Scope::Global));
    Ok(())
  });
  DefPrimitive!("\\tablelasttail{}", sub[(tokens)] {
    assign_value("SUPERTABULAR_LASTTAIL", Stored::Tokens(tokens), Some(Scope::Global));
    Ok(())
  });

  // Emit the head/tail: body returns Vec<Token> directly (not Result)
  DefMacro!("\\@supertabular@head", sub[_args] {
    let head = lookup_value("SUPERTABULAR_FIRSTHEAD")
      .or_else(|| lookup_value("SUPERTABULAR_HEAD"));
    if let Some(Stored::Tokens(ref toks)) = head {
      let mut result = vec![T_CS!("\\lx@alignment@begin@heading")];
      result.extend_from_slice(toks.unlist_ref());
      result.push(T_CS!("\\lx@alignment@end@heading"));
      result
    } else {
      Vec::new()
    }
  });

  DefMacro!("\\@supertabular@tail", sub[_args] {
    let tail = lookup_value("SUPERTABULAR_LASTTAIL")
      .or_else(|| lookup_value("SUPERTABULAR_TAIL"));
    if let Some(Stored::Tokens(ref toks)) = tail {
      let mut result = vec![T_CS!("\\lx@alignment@begin@heading")];
      result.extend_from_slice(toks.unlist_ref());
      result.push(T_CS!("\\lx@alignment@end@heading"));
      result
    } else {
      Vec::new()
    }
  });

  // ======================================================================
  // Captions

  RawTeX!(r"\newif\if@topcaption\@topcaptiontrue");

  DefMacro!("\\topcaption",    r"\@topcaptiontrue\tablecaption");
  DefMacro!("\\bottomcaption", r"\@topcaptionfalse\tablecaption");

  DefPrimitive!("\\tablecaption []{}", sub[(toccaption, caption)] {
    if let Some(tc) = toccaption {
      assign_value("SUPERTABULAR_TOCCAPTION", Stored::Tokens(tc), None);
    }
    assign_value("SUPERTABULAR_CAPTION", Stored::Tokens(caption), None);
    Ok(())
  });

  DefMacro!("\\@supertabular@topcaption",    r"\if@topcaption\@supertabular@docaption\fi");
  DefMacro!("\\@supertabular@bottomcaption", r"\if@topcaption\else\@supertabular@docaption\fi");

  DefMacro!("\\@supertabular@docaption", sub[_args] {
    let cap = lookup_value("SUPERTABULAR_CAPTION");
    let toccap = lookup_value("SUPERTABULAR_TOCCAPTION");
    if let Some(Stored::Tokens(ref c)) = cap {
      let mut result: Vec<Token> = vec![T_CS!("\\lx@caption@step"), T_CS!("\\@caption"), T_BEGIN!()];
      result.extend(Explode!("table"));
      result.push(T_END!());
      // The short caption is the caption itself when none is given (supertabular.sty's
      // `\@dblarg`; KNOWN_PERL_ERRORS #468): a `#1[#2]#3` `\@caption` finds its `[`. Braced,
      // as `\@xdblarg`'s `[{#2}]`, so a `]` in it ("Dimensions [mm]") does not end it.
      result.push(T_OTHER!("["));
      result.push(T_BEGIN!());
      match toccap {
        Some(Stored::Tokens(ref tc)) if !tc.is_empty() => result.extend_from_slice(tc.unlist_ref()),
        _ => result.extend_from_slice(c.unlist_ref()),
      }
      result.push(T_END!());
      result.push(T_OTHER!("]"));
      result.push(T_BEGIN!());
      result.extend_from_slice(c.unlist_ref());
      result.push(T_END!());
      result
    } else {
      Vec::new()
    }
  });

  // ======================================================================

  DefPrimitive!("\\@supertabular@clear", sub[_args] {
    assign_value("SUPERTABULAR_TOCCAPTION", false, Some(Scope::Global));
    assign_value("SUPERTABULAR_CAPTION", false, Some(Scope::Global));
    Ok(())
  });

  // supertabular.sty:75 resets only its caption's size: the table keeps the surrounding size
  // (witness 2605.21625, 2605.00163 A2.T2).
  DefMacro!("\\@supertabular@start",  r"\lx@float@keepsize\begin{table}\@supertabular@topcaption");
  DefMacro!("\\@supertabular@finish", r"\@supertabular@bottomcaption\end{table}\@supertabular@clear");

  DefMacro!("\\shrinkheight{Dimension}", None);

  // supertabular.sty:62-63, :515-543 (v4.2c, TL 2025): the page-break step `\ST@newpage` (close the tabular,
  // `\newpage`, reopen it under the head). The binding sets a supertabular as one table and never breaks it, so
  // nothing here calls it, but a style that patches the step reads it: dgruyter.sty:1704-1706
  // `\let\bareST@newpage\ST@newpage` `\expandafter\def\expandafter\ST@newpage\expandafter{\ST@newpage\noalign{…}}`
  // (176 papers shipping dgruyter.sty; 1503.04650, 1711.03341).
  // :64-67, :150-162: the registers of its page measure, which a row that keeps a group together compares with
  // `\ST@newpage` in the other branch (2611.08363; multirow.sty's `\STneed`): a whole page is always left.
  RawTeX!(r"\newdimen\ST@wd\newskip\ST@rightskip\newskip\ST@leftskip\newskip\ST@parfillskip
\newdimen\ST@pageleft\newdimen\ST@headht\newdimen\ST@tailht\newdimen\ST@pagesofar\newdimen\ST@pboxht
\newdimen\ST@rowht\newdimen\ST@prevht\newdimen\ST@toadd\newdimen\ST@dimen\newbox\ST@pbox
\ST@pageleft=\textheight");
  RawTeX!(r"\newif\ifST@star
\newif\ifST@mp
\def\ST@newpage{%
  \noalign{\ST@trace\tw@{Starting new page, writing tail}}%
  \@tabletail
  \ifST@star
    \csname endtabular*\endcsname
  \else
    \endtabular
  \fi
  \ifST@mp
    \endminipage
  \fi
  \global\let\ST@skippage\ST@newpage
  \newpage\@calnextpageht
  \let\ST@next\@tablehead
  \ST@trace\tw@{writing head}%
  \ifST@mp
    \noindent\minipage{\columnwidth}%
    \parfillskip\ST@parfillskip
    \rightskip \ST@rightskip
    \leftskip \ST@leftskip
  \fi
  \noindent
  \ifST@star
    \expandafter\csname org@tabular*\expandafter\endcsname
    \expandafter{\expandafter\ST@wd\expandafter}%
    \expandafter{\ST@tableformat}%
  \else
    \expandafter\org@tabular\expandafter{\ST@tableformat}%
  \fi}");
});
