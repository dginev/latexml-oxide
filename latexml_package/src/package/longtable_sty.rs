use std::collections::VecDeque;

use latexml_core::alignment::{RowDisposition, template::Row};

use crate::prelude::*;

#[rustfmt::skip]
LoadDefinitions!({
  // Perl: longtable.sty.ltxml
  // NOTE: The way the headers & footers are captured causes trailing \hlines
  // to generate empty rows.

  // Environment \begin{longtable}[align]{pattern} ... \end{longtable}
  // Perl `\longtable[]{}` → the table, split as longtable.sty splits it: `\longtable` opens a group and calls
  // `\LT@array[#1]#2` (longtable.sty:105-108), which builds the table, and `\endlongtable` closes that group
  // (:278). A package that redefines `\longtable` and calls `\LT@array` keeps the table: aalongtable.sty (EDP
  // Sciences 2004, shipped with A&A papers; anlongtable.sty the same) is `\def\longtable{\par\onecolumn\clearpage
  // \begingroup\@ifnextchar[\LT@array{\LT@array[x]}}` (81 of run 340's 107 longtable Error→Fatal papers: 0707.2342,
  // 0708.2676, 0804.2184, 1102.5033, 1908.10340). Guard `perfect_kernel_batch65h::package_longtable_calls_lt_array`.
  // (A&A's aalongtable.sty declares itself longtable and loads it: longtable's extension, read raw after this
  // binding, its `\longtable` (`\par\onecolumn\clearpage…`, no check) standing for the document: OD #731 rule 12;
  // 1406.2868, 1412.3469.)
  // The real body's prefix (longtable.sty:91-106): preamble patches split `\longtable` at its `\LT@err` (1409.6572,
  // 1503.02372, 1702.08827, 1909.09200, 2503.01096). Its `\if@noskipsec\mbox{}\par\fi` is left out: `\document` does
  // not reset `\if@noskipsec` here (latex.ltx:9509; row NOSKIPRESET, repro
  // `paragraph-mode/noskipsec_reset_by_document_red.tex`).
  DefMacro!("\\longtable", r"\par\@nobreakfalse
    \ifx\multicols\@undefined\else\ifnum\col@number>\@ne\@twocolumntrue\fi\fi
    \if@twocolumn\LT@err{longtable not in 1-column mode}\@ehc\fi
    \begingroup\@ifnextchar[\LT@array{\LT@array[x]}");
  // A paper's own longtable keeps its `\longtable` (OD #731 rule 15; astro-ph0411798's mytable.sty, its check
  // commented out); one equal to a stock meaning below leaves this one (OD #1202, row NOSKIPRESET).
  RawTeX!(r"\def\lx@LT@stock@longtable{\par\if@noskipsec\mbox{}\par\fi\@nobreakfalse
    \ifx\multicols\@undefined\else\ifnum\col@number>\@ne\@twocolumntrue\fi\fi
    \if@twocolumn\LT@err{longtable not in 1-column mode}\@ehc\fi\UseTaggingSocket{tbl/vmode/begin}%
    \begingroup\@ifnextchar[\LT@array{\LT@array[x]}}
\def\lx@LT@stock@longtable@untagged{\par\if@noskipsec\mbox{}\par\fi\@nobreakfalse
    \ifx\multicols\@undefined\else\ifnum\col@number>\@ne\@twocolumntrue\fi\fi
    \if@twocolumn\LT@err{longtable not in 1-column mode}\@ehc\fi
    \begingroup\@ifnextchar[\LT@array{\LT@array[x]}}");
  declare_copy_environment("longtable", "longtable", "\\LT@array", &[
    "\\lx@LT@stock@longtable",
    "\\lx@LT@stock@longtable@untagged",
  ]);
  // longtable.sty:47, an Error as in TeX (DG rulings 2026-12-02, 2026-12-03; OD #1197): its callers here are the column
  // check above (the table still converts whole) and the unrun `\LT@output` (1406.2868, astro-ph0411798). Perl's
  // longtable.sty.ltxml has no check.
  RawTeX!(r"\def\LT@err{\PackageError{longtable}}");
  // longtable.sty:487-517, never run (no output routine); the same patches split it at its `\@outputpage`s
  RawTeX!(r"\def\LT@output{\ifnum\outputpenalty<-\@Mi
      \ifnum\outputpenalty>-\LT@end@pen\LT@err{floats and marginpars not allowed in a longtable}\@ehc
      \else\setbox\z@\vbox{\unvbox\@cclv}\ifdim\ht\LT@lastfoot>\ht\LT@foot
        \dimen@\pagegoal\advance\dimen@\ht\LT@foot\advance\dimen@-\ht\LT@lastfoot
        \ifdim\dimen@<\ht\z@\setbox\@cclv\vbox{\unvbox\z@\copy\LT@foot\vss}\@makecol\@outputpage
          \global\vsize\@colroom\setbox\z@\vbox{\box\LT@head}\fi\fi
        \unvbox\z@\box\ifvoid\LT@lastfoot\LT@foot\else\LT@lastfoot\fi\fi
    \else\setbox\@cclv\vbox{\unvbox\@cclv\copy\LT@foot\vss}\@makecol\@outputpage
      \global\vsize\@colroom\copy\LT@head\nobreak\fi}");
  DefMacro!("\\LT@array[]{}",
    r"\lx@longtable@bindings{#2}\@@longtable[#1]{#2}\lx@begin@alignment");
  // The table ends in `\LT@echunk`, as longtable.sty's last chunk does (:251-283), so that a class that writes
  // `\endlongtable` again with longtable's own steps closes it (nddiss2e.cls:711-736; 2304.12955 lost 44,600 words).
  // The column widths those steps save and compare do not exist here.
  DefMacro!("\\LT@echunk", r"\lx@end@alignment\@end@tabular\aftergroup\lx@longtable@labeltype");
  RawTeX!(r"\let\LT@save@row\@empty\let\LT@@save@row\@empty
\let\LT@entry\@gobbletwo\let\LT@entry@chop\@gobbletwo\let\LT@entry@write\@gobbletwo
\def\LT@start{\setbox\z@\box\voidb@x}\let\LT@get@widths\relax
\def\LT@warn{\PackageWarning{longtable}}\let\LT@final@warn\relax\mathchardef\LT@end@pen30000");
  DefMacro!("\\endlongtable", r"\LT@echunk\endgroup");
  // {longtable*} is defined in revtex4-1 to be able to span a two column document
  DefMacro!("\\csname longtable*\\endcsname", r"\begingroup\LT@array");
  DefMacro!("\\csname endlongtable*\\endcsname", r"\LT@echunk\endgroup");
  // acro.sty's `patch/longtable` (default true) `\patchcmd`s longtable.sty's `\endlongtable` at
  // begindocument/before to switch acronyms off in repeated table heads, which a table here never
  // has; this `\endlongtable` is not longtable.sty's, so the patch failed with "Patching `longtable'
  // failed" (2310.14606, 2606.11983). The key goes off whichever package loads first, where it
  // exists (acro v2 has no `patch/` keys).
  RawTeX!(r"\def\lx@acro@nolongtablepatch{\csname keys_if_exist:nnT\endcsname{acro}{patch/longtable}
    {\acsetup{patch/longtable=false}}}
\@ifpackageloaded{acro}{\lx@acro@nolongtablepatch}{\AddToHook{package/acro/after}{\lx@acro@nolongtablepatch}}");

  DefMacro!("\\@gobble@optional[]", None);
  DefMacro!("\\lx@LT@newpage", "\\noalign{\\break}");

  DefConstructor!("\\@@longtable OptionalPosition Undigested DigestedBody",
    "<ltx:table xml:id='#id' inlist='#inlist' labels='#label'>#tags#headcaptions#3#bodycaptions#footcaptions</ltx:table>",
    reversion => r"\begin{longtable}[#1]{#2}#3\end{longtable}",
    before_digest => {
      bgroup();
      // longtable.sty:135-137: inside the table `\newpage` = `\noalign
      // {\break}`, `\pagebreak`/`\nopagebreak` = `\noalign{…}` — vertical
      // commands between rows must take tex.web §785's no_align branch, not
      // start a row (harmony: `\newpage` between `\hline` rows → "`\noalign`
      // cannot be used here" + row desync). `\clearpage` is not redefined
      // (pdflatex errors too). Group-local, as longtable's own `\def`s.
      // Guard: `perfect_kernel_batch54::longtable_page_commands_between_rows_are_noalign`.
      let_i(&T_CS!("\\pagebreak"), &T_CS!("\\@gobble@optional"), None);
      let_i(&T_CS!("\\nopagebreak"), &T_CS!("\\@gobble@optional"), None);
      let_i(&T_CS!("\\newpage"), &T_CS!("\\lx@LT@newpage"), None);
      // longtable.sty:175 `\let\par\@empty`: an `\edef` in a cell drops a blank line (2509.19607).
      let_i(&T_CS!("\\par"), &T_CS!("\\@empty"), None);
    },
    after_digest => sub[whatsit] {
      // Insert properties from LONGTABLE_PROPERTIES
      if let Some(Stored::HashStored(ref map)) = lookup_value("LONGTABLE_PROPERTIES") {
        for (k, v) in map.iter() {
          with(*k, |key| whatsit.set_property(key, v.clone()));
        }
      }
      // The shown head's captions and the body's nearer its top, the body's others, the foot's, each group's in
      // order (0904.2362). longtable prints a body caption as a row where it is written (longtable.sty:458-469
      // `\LT@c@ption`), so one after the rows is under the table (issue 1250; OD #1268). Perl's `HEAD_CAPTIONS ||
      // CAPTIONS` (longtable.sty.ltxml:51) set the body's last above the table and dropped the others (OD #1187,
      // KNOWN_PERL_ERRORS #1421; 1601.05028, 2512.11409's `\caption*` note).
      let lead = leading_body_captions();
      let mut body = take_standing_captions();
      let mut head = match lookup_value("LONGTABLE_HEAD_CAPTIONS") {
        Some(Stored::VecDigested(captions)) => captions,
        _ => Vec::new(),
      };
      head.extend(body.drain(..body.len().min(2 * lead)));
      let mut foot = match lookup_value("LONGTABLE_FOOT_CAPTIONS") {
        Some(Stored::VecDigested(captions)) => captions,
        _ => Vec::new(),
      };
      if ![&head, &body, &foot].into_iter().any(|captions| show_a_caption(captions)) {
        let (hidden_head, hidden_foot) = hidden_captions();
        head.extend(hidden_head);
        foot.extend(hidden_foot);
      }
      // (in the List of Tables where a caption is listed, a hidden group's for a table that shows none listed: each
      // writes its line with the page that prints it, longtable.sty:464-469)
      if ![&head, &body, &foot].into_iter().any(|captions| !listed_captions(captions).is_empty())
        && let (hidden_head, hidden_foot) = hidden_captions()
        && let Some(toccaption) = hidden_head.first().or(hidden_foot.first())
      {
        head.extend([toccaption.clone(), Digested::from(List::new(Vec::new()))]);
      }
      if [&head, &body, &foot].into_iter().any(|captions| !listed_captions(captions).is_empty()) {
        whatsit.set_property("inlist", "lot");
      }
      for (part, pairs) in [("headcaptions", head), ("bodycaptions", body), ("footcaptions", foot)] {
        let mut boxes = Vec::new();
        for pair in pairs.as_chunks::<2>().0 {
          assign_value("LONGTABLE_BODY_CAPTION", Stored::VecDigested(pair.to_vec()), Some(Scope::Global));
          boxes.push(digest_text(Tokens!(T_CS!("\\lx@longtable@bodycaption")))?);
        }
        if !boxes.is_empty() {
          whatsit.set_property(part, Digested::from(List::new(boxes)));
        }
      }
      // Insert label
      if let Some(Stored::String(label)) = lookup_value("LONGTABLE_LABEL") {
        whatsit.set_property("label", to_string(label));
      }
      // Reinsert head/foot rows into alignment
      if let Some(alignment) = lookup_alignment()
        && let Some(data) = alignment.alignment_cell() {
          let mut al = data.borrow_mut();
          let head = std::mem::take(&mut al.head_rows);
          let foot = std::mem::take(&mut al.foot_rows);
          if !head.is_empty() {
            al.prepend_rows(head);
          }
          if !foot.is_empty() {
            al.append_rows(foot);
          }
        }
      Ok(Vec::new())
    },
    mode => "restricted_horizontal");

  DefConstructor!("\\lx@longtable@bodycaption", "?#caption(<ltx:caption>#caption</ltx:caption>)?#toccaption(<ltx:toccaption>#toccaption</ltx:toccaption>)",
    after_digest => sub[whatsit] {
      if let Some(Stored::VecDigested(captions)) = lookup_value("LONGTABLE_BODY_CAPTION") {
        set_captions(whatsit, &captions);
      }
      Ok(Vec::new())
    });

  DefPrimitive!("\\lx@longtable@bindings AlignmentTemplate", sub[(template)] {
    longtable_bindings(template)?;
    Ok(())
  });

  // These macros appear within the longtable, at the beginning.
  // They cut off the previous lines to be used as headers or footers.
  DefMacro!("\\lx@longtable@endfirsthead", r"\crcr\noalign{\lx@longtable@grab{FIRSTHEAD}}");
  DefMacro!("\\lx@longtable@endhead",      r"\crcr\noalign{\lx@longtable@grab{HEAD}}");
  DefMacro!("\\lx@longtable@endfoot",      r"\crcr\noalign{\lx@longtable@grab{FOOT}}");
  DefMacro!("\\lx@longtable@endlastfoot",  r"\crcr\noalign{\lx@longtable@grab{LASTFOOT}}");
  // Real longtable `\kill` is `\LT@echunk` — it ENDS the current row (the row
  // is measured for widths then discarded). Model that faithfully: end the row
  // via `\crcr` (which closes the column's `\vtop{\hbox{…` boxing through the
  // normal cr path, exactly like `\\`), with a flag that tells the alignment
  // driver to drop the just-ended row. The older `\crcr\noalign{marker}` form
  // (still defined below for compatibility) leaked the cell box / popped the
  // wrong row; the row's `RowDisposition::Drop` avoids both. Witness 2010.09763.
  DefPrimitive!("\\lx@longtable@kill@flag", sub[_args] {
    dispose_current_row(RowDisposition::Drop);
    Ok(())
  });
  DefMacro!("\\lx@longtable@kill",         r"\lx@longtable@kill@flag\crcr");

  DefPrimitive!("\\lx@longtable@grab{}", sub[(name_arg)] {
    let name = name_arg.to_string();
    if let Some(alignment) = lookup_alignment()
      && let Some(data) = alignment.alignment_cell() {
        let mut al = data.borrow_mut();
        // Remove all preceding rows and mark columns as thead.
        let mut rows = Vec::new();
        while let Some(mut row) = al.remove_row() {
          for col in row.get_columns_mut() {
            col.thead_in_column = true;
          }
          rows.push(row);
        }
        rows.reverse(); // restore original order (remove_row pops from back)
        // A group's rows and captions (each since the last `\endX`; two in 0904.2362's first head) replace its part's:
        // a later `\endhead`/`\endfoot` replaces the earlier (OD #1187; Perl keeps the first) unless `\endfirsthead`/
        // `\endlastfoot` set it (longtable.sty:520-557, :554, :239). None pass on (KNOWN_PERL_ERRORS #1333).
        let group_captions = take_standing_captions();
        // (the last `\endhead`'s and `\endfoot`'s listed captions, for a table that shows none: `hidden_captions`)
        let tablecaption = matches!(remove_value("LONGTABLE_TABLECAPTION"), Some(Stored::Bool(true)));
        if let "HEAD" | "FOOT" = name.as_str() {
          let listed = if tablecaption { Vec::new() } else { listed_captions(&group_captions) };
          assign_value(&s!("LONGTABLE_{name}_LISTED"), Stored::VecDigested(listed), Some(Scope::Global));
        }
        let shown = |part: &str, hider: &str| !matches!(lookup_value(part), Some(Stored::String(by)) if by == pin(hider));
        let group = match name.as_str() {
          "FIRSTHEAD" => Some(("LONGTABLE_HEAD", "LONGTABLE_HEAD_CAPTIONS", true)),
          "HEAD" => Some(("LONGTABLE_HEAD", "LONGTABLE_HEAD_CAPTIONS", shown("LONGTABLE_HEAD", "FIRSTHEAD"))),
          "LASTFOOT" => Some(("LONGTABLE_FOOT", "LONGTABLE_FOOT_CAPTIONS", true)),
          "FOOT" => Some(("LONGTABLE_FOOT", "LONGTABLE_FOOT_CAPTIONS", shown("LONGTABLE_FOOT", "LASTFOOT"))),
          _ => None,
        };
        if let Some((part, captions, true)) = group {
          if part == "LONGTABLE_HEAD" {
            al.head_rows = rows;
          } else {
            al.foot_rows = rows;
          }
          assign_value(part, Stored::String(pin(&name)), Some(Scope::Global));
          let value = if group_captions.is_empty() { Stored::None } else { Stored::VecDigested(group_captions) };
          assign_value(captions, value, Some(Scope::Global));
        }
      }
    Ok(())
  });

  DefConstructor!("\\lx@longtable@kill@marker", "", reversion => "\\kill",
    after_digest => sub[_args] {
      if let Some(alignment) = lookup_alignment()
        && let Some(data) = alignment.alignment_cell() {
          data.borrow_mut().remove_row();
        }
      Ok(Vec::new())
    });

  // Caption gets redefined. The list entry is the `[short]`, or the caption without one, chosen as the kernel's
  // `\@caption@@@` does (a `[short]` opening with a conditional, KNOWN_PERL_ERRORS #468).
  DefMacro!(
    "\\lx@longtable@captionsetup OptionalMatch:* {}",
    "\\noalign{\\lx@longtable@saved@captionsetup{#2}}"
  );
  // BEYOND-PERL (issue #534, OXIDIZED_DESIGN divergence): drop the now-empty
  // caption row. In real longtable.sty the caption is ONE full-width row —
  // `\LT@makecaption` emits `\LT@mcol\LT@cols c{..}` (longtable.sty:476), and
  // `\LT@mcol` is `\multicolumn` (longtable.sty:127) — i.e. a single
  // \multicolumn{ncols}{c}{caption} cell spanning every column, terminated by
  // the user's `\\`. LaTeXML hoists that text into <ltx:caption> above, so the
  // spanning row is left holding nothing; because LaTeXML models it with the
  // plain column template (not a \multicolumn), it degrades to a row of empty
  // per-column cells rather than vanishing. Perl keeps that stray empty
  // <ltx:tr> (byte-for-byte parity confirmed on 0.8.8); pdflatex shows the
  // caption as spanning text with no blank body row. Since the whole row was
  // only ever the caption, drop it entire: `\lx@longtable@caption@row` routes the row to
  // `caption_row_notes` (the alignment's `RowDisposition::Route`) and the caption's terminating `\\` removes
  // it, as `\kill`'s `Drop` does. Uniform
  // across positions (start/middle/end) and whether the caption sits in the body (no
  // `\endhead`) or a grabbed head/foot — there the row is dropped before `\lx@longtable@grab`,
  // the text still moves CAPTIONS→HEAD_CAPTIONS. A row with an `&` after the caption is not
  // the caption's alone and is kept: the caption spans every column (`\LT@mcol\LT@cols`), so
  // pdflatex reports "Extra alignment tab" and still typesets what follows, the cells of a
  // `\caption{…}\label{…}` with no `\\` before the head row (65h). The reset in
  // longtable_bindings guards the malformed caption-without-`\\` case from leaking the flag
  // into the next table's first row. Guards `53_alignment::longtable_caption_test`,
  // `perfect_kernel_batch65h::longtable_caption_row_without_its_cr_keeps_the_next_row`.
  // The caption's text, `\lx@longtable@caption@text{<short>}{<caption>}`, is apart from the row the caption ends
  // (`\lx@longtable@caption@row`): a class whose own longtable makes its caption a `\noalign` takes the text without
  // the row (pasj00.cls `\@lt@setcaption`, latexml_contrib `pasj00_cls::pasj_class`).
  // longtable.sty:471-474 `\LT@capti@n`: `\caption*{text}` is `\LT@c@ption\@gobble[]{text}`, the text alone — no
  // "Table n:" (the `\@gobble` eats `\fnum@table`), no List of Tables line (`[]` empty); the table keeps the number its
  // begin stepped. Perl's `\lx@longtable@caption[]{}` (longtable.sty.ltxml:127) has no star and took `*` as the caption
  // ("Table 2: *", the text lost; KNOWN_PERL_ERRORS #363). Guard
  // `perfect_kernel_batch77s::longtable_starred_caption_keeps_its_text`. With caption loaded the text takes caption's
  // fonts, as its `\LT@makecaption` makes every longtable caption (caption.sty:1167; `\lx@format@scaption@@`).
  DefMacro!("\\lx@longtable@caption",
    r"\@ifstar\lx@longtable@scaption\lx@longtable@caption@nostar");
  // pdflatex prints nothing of a `\tablecaption` (deluxetable_sty.rs, emulateapj_cls.rs) in a longtable, so a hidden
  // group that holds one stays hidden (OD #1187).
  DefMacro!("\\lx@longtable@tablecaption", sub[_args] {
    assign_value("LONGTABLE_TABLECAPTION", true, Some(Scope::Global));
    Ok(Tokens!(T_CS!("\\lx@longtable@saved@tablecaption")))
  });
  // An empty list entry, `\caption[]{text}`'s, writes no List of Tables line; `\caption{text}`'s is its text, and a
  // space is one (longtable.sty:464-469, :474 `\@xdblarg`).
  DefMacro!("\\lx@longtable@caption@nostar[]{}", sub[(short, caption)] {
    let mut call = if short.as_ref().unwrap_or(&caption).is_empty() {
      Invocation!(T_CS!("\\lx@longtable@caption@unlisted"), vec![Some(caption)])
    } else {
      Invocation!(T_CS!("\\lx@longtable@caption@text"), vec![Some(short.unwrap_or_default()), Some(caption)])
    }.unlist();
    call.push(T_CS!("\\lx@longtable@caption@row"));
    Ok(Tokens::new(call))
  });
  DefMacro!("\\lx@longtable@caption@unlisted{}",
    r"\lx@longtable@caption@{}{\begingroup\lx@longtable@format\lx@format@caption@@{table}{#1}\endgroup}");
  DefMacro!("\\lx@longtable@scaption{}",
    r"\lx@longtable@caption@{}{\lx@format@scaption@@{table}{#1}}\lx@longtable@caption@row");
  // longtable.sty:475-483 `\LT@makecaption` sets "Table 1: text" itself (`#1{#2: }#3`), whatever the class's
  // `\@makecaption` is (IEEEtran's "TABLE I" over its text, amsart's "Table 1. text": `\lx@makecaption`,
  // latex_constructs_rust_only.rs); caption, when loaded (not its kernel alone), formats it as a table's
  // (caption.sty:1167), and a binding that ports its class's or package's own `\LT@makecaption` as its table format
  // marks it (`\lx@longtable@classformat`: emulateapj.cls:1303-1313, caption2.sty:338). Guards
  // `perfect_kernel_batch78y::{ieeetran_listings_caption_takes_the_figure_format,
  // amsart_newfloat_caption_takes_the_class_format, caption_under_an_ams_class_closes_every_type_with_a_period}`.
  DefMacro!("\\lx@longtable@caption@text{}{}",
    r"\lx@longtable@caption@{\lx@format@toctitle@@{table}{\lx@toc@copy@text{#1}{#2}}}{\begingroup\lx@longtable@format\lx@format@caption@@{table}{#2}\endgroup}");
  RawTeX!(r"\def\lx@longtable@format{\@ifundefined{lx@longtable@classformat}{\@ifpackageloaded{caption}%
{\@ifundefined{lx@caption@kernel@only}{}{\lx@longtable@ownformat}}{\lx@longtable@ownformat}}{}}
\def\lx@longtable@ownformat{\long\def\format@title@table##1{\lx@tag[][: ]{\lx@fnum@@{table}}##1}}");
  DefPrimitive!("\\lx@longtable@caption@{}{}", sub[(toccap, cap)] {
    // caption's `\LT@makecaption` (caption.sty:1167, :1171): `\caption@LT@settype` — the table
    // type, a pending continuation cleared — and `\caption@prepare@stepcounter` (the table was
    // stepped at the longtable's begin). Guard
    // `perfect_kernel_batch56::continuedfloat_scope_opens_where_caption_sets_the_type`.
    engine::latex_constructs::begin_float_continuation("table");
    engine::latex_constructs::prepare_float_step("table")?;
    // Perl: AssignValue(LONGTABLE_CAPTIONS => [DigestText($toccap), DigestText($cap)], 'global')
    // caption.sty:1169: `position=auto` is top while the table has no row (`\LT@rows`; caption_sty.rs, issue #787).
    let rows = lookup_alignment()
      .and_then(|a| a.alignment_cell().map(|data| data.borrow().rows().len()))
      .unwrap_or_default();
    let auto = if rows > 1 { "bottom" } else { "top" };
    assign_value("lx@caption@auto", Stored::String(pin(auto)), Some(Scope::Global));
    // `\LT@makecaption` sets the caption in a `\parbox` (longtable.sty:476), whose `\@parboxrestore` makes `\\` the line
    // break (latex.ltx:16288): a `\\` in the text is no row end (`\caption*{A \\ B}` in a `p{}` column ended the row
    // there, the table lost; 2307.08421). Repro alignment-bindings/longtable_caption_line_break_is_no_row_end. The
    // list entry is read in the same group, where longtable writes it with `\\` let to `\space` (longtable.sty:464;
    // row LTLOTCR).
    bgroup();
    Let!("\\\\", "\\@normalcr");
    let digested = digest_text(toccap).and_then(|toc| Ok((toc, digest_text(cap)?)));
    egroup()?;
    let (toccap_digested, cap_digested) = digested?;
    assign_value("lx@caption@auto", Stored::None, Some(Scope::Global));
    // A caption no head or foot took before this one stays in the body (LTBODYCAP).
    if let Some(Stored::VecDigested(standing)) = lookup_value("LONGTABLE_CAPTIONS") {
      standing.into_iter().for_each(|caption| push_digested("LONGTABLE_BODY_CAPTIONS", caption));
    }
    // The body rows before each standing caption, for its edge (`leading_body_captions`; issue 1250, OD #1268).
    let mut rows_before = match lookup_value("LONGTABLE_CAPTION_ROWS") {
      Some(Stored::VecDequeStored(counts)) => counts,
      _ => VecDeque::new(),
    };
    rows_before.push_back(Stored::Int(rows_before_caption() as i64));
    assign_value("LONGTABLE_CAPTION_ROWS", Stored::VecDequeStored(rows_before), Some(Scope::Global));
    let captions = Stored::VecDigested(vec![toccap_digested, cap_digested]);
    assign_value("LONGTABLE_CAPTIONS", captions, Some(Scope::Global));
    Ok(())
  });
  // A caption whose row already holds a cell's text (`x & \caption{…}\\`) is no row of its own: longtable's `\caption`
  // is a `\noalign` (longtable.sty:455-457 `\LT@caption`), which pdflatex reports as "Misplaced \noalign" and
  // typesets the cells around it, so the row keeps them (it was dropped whole with the caption, "x" lost with 0
  // errors). A caption opening its row alone — directly or in a spanning `\multicolumn` — still leaves the row empty,
  // dropped as above.
  DefPrimitive!("\\lx@longtable@caption@row", sub[_args] {
    let text_before = lookup_alignment().is_some_and(|stored| {
      stored.alignment_cell().is_some_and(|cell| {
        let alignment = cell.borrow();
        let current = alignment.current_column_number();
        alignment.is_in_column()
          && current > 1
          && alignment.current_row().is_some_and(|row| {
            row.get_columns().iter().take(current - 1).any(|column| {
              column.boxes.as_ref().is_some_and(typesets_content)
            })
          })
      })
    });
    if text_before {
      Error!(
        "unexpected",
        "\\caption",
        "Misplaced \\noalign: a longtable \\caption begins its row; the cells before it are kept"
      );
    } else {
      dispose_current_row(RowDisposition::Route(caption_row_notes));
      // The caption is a `\multicolumn` (longtable.sty:475-476 `\LT@mcol\LT@cols c`): its `\omit` drops the first
      // column's `>{\raggedright}`, so the `\\` after it is the table's own (2603.15432).
      let_i(&T_CS!("\\\\"), &T_CS!("\\tabularnewline"), None);
    }
    Ok(())
  });
  // cleveref's `\label[type]{key}` (cleveref.sty `\label` takes an optional type) reads its type here too: read as the
  // key, `[` labelled the table and the rest was typeset. The type goes on after the table (`\endlongtable`'s
  // `\lx@longtable@labeltype`), where the built table is the object `\lx@label@type` finds — as the sites that move a
  // trailing `\label` into a caption give it (sect11.rs `typed_label`; KNOWN_PERL_ERRORS #998; 2508.14936, 30 Errors
  // -> 0). Without cleveref the type is read too (OXIDIZED_DESIGN #552). Guard
  // `perfect_kernel_batch77s::label_type_in_caption_text`.
  // Every `\label` in the table names it (LaTeX's `\@currentlabel` there is the table's number, or the enclosing unit's
  // before a `\caption`), so the table keeps them all: a notation table's `\label` per row with a `\pageref` beside it
  // (2211.06081: 3 dangling). Perl's `AssignValue(LONGTABLE_LABEL => …)` (longtable.sty.ltxml:134-135) kept the last
  // (KNOWN_PERL_ERRORS #1175).
  // The key is expanded, as LaTeX's `\label` writes it (`\protected@write\@auxout{}{\string\newlabel{#1}…}`): a key
  // built from macros (`\label{\FloatPre t:\ltbcp}`, 1703.09144's table chapters) labelled every such table with the
  // macro names, so each `\ref{MCSt:WBS}` dangled. Perl takes `ToString` of the unexpanded key (longtable.sty.ltxml:135;
  // KNOWN_PERL_ERRORS #1179).
  // (a label of the author's own step in a row, `\refstepcounter{r}\label{a}&…`, is the kernel's: the step's)
  DefPrimitive!("\\lx@longtable@label [] Semiverbatim", sub[(ty, label)] {
    if current_raw_refstep().is_some_and(|step| step.alone) {
      let mut tokens = engine::latex_constructs::label_type(ty);
      tokens.extend([T_CS!("\\lx@label"), T_BEGIN!()]);
      tokens.extend(label.unlist());
      tokens.push(T_END!());
      return Ok(digest(Tokens::new(tokens))?.unlist());
    }
    let label = clean_label(&Expand!(label).to_string(), None).into_owned();
    let labels = match lookup_value("LONGTABLE_LABEL") {
      Some(Stored::String(previous)) => {
        let previous = to_string(previous);
        if previous.split(' ').any(|known| known == label) {
          previous
        } else {
          s!("{previous} {label}")
        }
      },
      _ => label,
    };
    assign_value("LONGTABLE_LABEL", Stored::String(pin(labels)), Some(Scope::Global));
    assign_value("LONGTABLE_LABEL_TYPE", ty.map_or(Stored::None, Stored::Tokens), Some(Scope::Global));
    Ok(())
  });
  DefMacro!("\\lx@longtable@labeltype", sub[_args] {
    let ty = lookup_value("LONGTABLE_LABEL_TYPE");
    assign_value("LONGTABLE_LABEL_TYPE", Stored::None, Some(Scope::Global));
    match ty {
      Some(Stored::Tokens(ty)) => Ok(Tokens::new(engine::latex_constructs::label_type(Some(ty)))),
      _ => Ok(Tokens!()),
    }
  });

  // Not used, but must be defined.
  TeX!(r"\newskip\LTleft \LTleft=0pt plus 1fill
\newskip\LTright \LTright=0pt plus 1fill
\newskip\LTpre \LTpre=12pt plus 4pt minus 4pt
\newskip\LTpost \LTpost=12pt plus 4pt minus 4pt
\newdimen\LTcapwidth \LTcapwidth=4in
\newcount\LTchunksize \LTchunksize=200
\newcount\LT@cols
\newcount\LT@rows
");
  let_i(&T_CS!("\\c@LTchunksize"), &T_CS!("\\LTchunksize"), None);

  TeX!(r"\newbox\LT@head
\newbox\LT@firsthead
\newbox\LT@foot
\newbox\LT@lastfoot
\newbox\LT@gbox
");

  let_i(&T_CS!("\\setlongtables"), &T_CS!("\\relax"), None);
  // longtable.sty:76-78: the table/chunk counters packages read
  // (topiclongtable.sty `\theLT@tables`).
  RawTeX!(r"\newcounter{LT@tables}\providecommand\theHLT@tables{\theLT@tables}\newcounter{LT@chunks}[LT@tables]");
});

fn longtable_bindings(template: Template) -> Result<()> {
  // ltcaption.sty's `\caption@LT@setup`: the table's captions take `\captionsetup[longtable]` (caption_sty.rs).
  assign_value("lx@caption@longtable", Stored::Bool(true), None);
  let mut props = SymHashMap::default();
  props.insert("guess_headers", Stored::Bool(false));
  // longtable.sty:133 `\let\\\LT@tabularcr`, which opens with no brace (`\noalign\\` is "Missing { inserted")
  props.insert("row_end", Stored::Token(T_CS!("\\LT@tabularcr")));
  tabular_bindings(template, props, HashMap::default())?;
  let_i(
    &T_CS!("\\endfirsthead"),
    &T_CS!("\\lx@longtable@endfirsthead"),
    None,
  );
  let_i(&T_CS!("\\endhead"), &T_CS!("\\lx@longtable@endhead"), None);
  let_i(&T_CS!("\\endfoot"), &T_CS!("\\lx@longtable@endfoot"), None);
  let_i(
    &T_CS!("\\endlastfoot"),
    &T_CS!("\\lx@longtable@endlastfoot"),
    None,
  );
  let_i(&T_CS!("\\caption"), &T_CS!("\\lx@longtable@caption"), None);
  let_i(&T_CS!("\\label"), &T_CS!("\\lx@longtable@label"), None);
  // caption.sty:1142-1147 (`\caption@AtBeginLongtable`): inside a longtable `\captionsetup` is a `\noalign`, so one
  // between rows does not open a row (2310.02059: `\captionsetup{…}` before the `\hline` of a head).
  if lookup_definition(&T_CS!("\\captionsetup"))?.is_some() {
    let_i(
      &T_CS!("\\lx@longtable@saved@captionsetup"),
      &T_CS!("\\captionsetup"),
      None,
    );
    let_i(
      &T_CS!("\\captionsetup"),
      &T_CS!("\\lx@longtable@captionsetup"),
      None,
    );
  }
  let tablecaption = T_CS!("\\tablecaption");
  let wrapped = T_CS!("\\lx@longtable@tablecaption");
  if lookup_definition(&tablecaption)?.is_some() && !x_equals(&tablecaption, &wrapped) {
    let_i(
      &T_CS!("\\lx@longtable@saved@tablecaption"),
      &tablecaption,
      None,
    );
    let_i(&tablecaption, &wrapped, None);
  }
  let_i(&T_CS!("\\kill"), &T_CS!("\\lx@longtable@kill"), None);

  assign_value("LONGTABLE_LABEL", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_LABEL_TYPE", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_CAPTIONS", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_BODY_CAPTIONS", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_CAPTION_ROWS", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_HEAD_CAPTIONS", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_FOOT_CAPTIONS", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_HEAD_LISTED", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_FOOT_LISTED", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_TABLECAPTION", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_HEAD", Stored::None, Some(Scope::Global));
  assign_value("LONGTABLE_FOOT", Stored::None, Some(Scope::Global));

  // properties happen too late!!! - do RefStepCounter now. The kernel's plain step
  // (`\@kernel@refstepcounter`, longtable.sty:115): caption types a longtable and prepares its
  // step only at its caption (`\lx@longtable@caption@`).
  let props = ref_step_counter("table", false)?;
  assign_value(
    "LONGTABLE_PROPERTIES",
    Stored::HashStored(props),
    Some(Scope::Global),
  );

  Ok(())
}

/// Sets `caption` and `toccaption` from a `[toccaption, caption]` pair, each that shows any text.
fn set_captions(whatsit: &mut Whatsit, captions: &[Digested]) {
  if let [toccaption, caption] = captions {
    for (name, value) in [("caption", caption), ("toccaption", toccaption)] {
      if !value.to_string().is_empty() {
        whatsit.set_property(name, value.clone());
      }
    }
  }
}

/// Whether any of the `[toccaption, caption]` pairs shows a caption.
fn show_a_caption(captions: &[Digested]) -> bool {
  let pairs = captions.as_chunks::<2>().0;
  pairs
    .iter()
    .any(|[_, caption]| !caption.to_string().is_empty())
}

/// The pairs longtable writes a List of Tables line for: not `\caption*`'s, nor `\caption[]`'s (longtable.sty:464-474).
fn listed_captions(captions: &[Digested]) -> Vec<Digested> {
  let pairs = captions.as_chunks::<2>().0;
  let listed = pairs
    .iter()
    .filter(|[toccaption, _]| !toccaption.to_string().is_empty());
  listed.flatten().cloned().collect()
}

/// What the head and the foot show of a table whose every caption stands in a hidden `\endhead` or `\endfoot`, printed
/// on its later pages alone (longtable.sty:487-517 `\LT@output`): their listed captions, a text in both above the table
/// only (1304.7938; OD #1187).
fn hidden_captions() -> (Vec<Digested>, Vec<Digested>) {
  let listed = |key| match lookup_value(key) {
    Some(Stored::VecDigested(captions)) => captions,
    _ => Vec::new(),
  };
  let head = listed("LONGTABLE_HEAD_LISTED");
  let texts: Vec<String> = head
    .iter()
    .skip(1)
    .step_by(2)
    .map(ToString::to_string)
    .collect();
  let foot = listed("LONGTABLE_FOOT_LISTED");
  let foot = foot
    .as_chunks::<2>()
    .0
    .iter()
    .filter(|[_, caption]| !texts.contains(&caption.to_string()));
  let foot = foot.flatten().cloned().collect();
  (head, foot)
}

/// Every caption standing, oldest first, as `[toccaption, caption]` pairs; both slots and their row counts are emptied.
fn take_standing_captions() -> Vec<Digested> {
  assign_value("LONGTABLE_CAPTION_ROWS", Stored::None, Some(Scope::Global));
  ["LONGTABLE_BODY_CAPTIONS", "LONGTABLE_CAPTIONS"]
    .into_iter()
    .flat_map(|key| {
      let standing = lookup_value(key);
      assign_value(key, Stored::None, Some(Scope::Global));
      match standing {
        Some(Stored::VecDigested(captions)) => captions,
        _ => Vec::new(),
      }
    })
    .collect()
}

/// How many standing body captions lead the table. longtable prints a caption between the rows where it is written; it
/// cannot sit in a tabular row here, so it goes to the nearer edge (OD #1268, row LTCAPMID): above with no body row
/// before it, below with none after; else above when the shown head's rows and the body's before it are no more than
/// the body's after it and the shown foot's (a tie above). Only rows the table shows count (`shown_rows`). Rows before
/// only grow and rows after only shrink, so these are a prefix. Read before the head and foot rows return.
fn leading_body_captions() -> usize {
  let Some((body, head, foot)) = lookup_alignment().and_then(|stored| {
    stored.alignment_cell().map(|cell| {
      let alignment = cell.borrow();
      (
        shown_rows(alignment.rows()),
        shown_rows(&alignment.head_rows),
        shown_rows(&alignment.foot_rows),
      )
    })
  }) else {
    return 0;
  };
  match lookup_value("LONGTABLE_CAPTION_ROWS") {
    Some(Stored::VecDequeStored(counts)) => counts
      .iter()
      .map(|count| match count {
        Stored::Int(before) => usize::try_from(*before).unwrap_or_default(),
        _ => 0,
      })
      .take_while(|&before| {
        let after = body.saturating_sub(before);
        before == 0 || (after > 0 && head + before <= after + foot)
      })
      .count(),
    _ => 0,
  }
}

/// The rows the table shows: not a rule's `\noalign` (a pseudo row) and with a cell that shows text
/// (`typesets_content`). A row of only a `\label{…}`, `\relax`, a rule, an empty box or a bare `\\` after the end
/// caption's `\\` is not counted, though it may still be emitted as an empty `<tr>`.
fn shown_rows<'a>(rows: impl IntoIterator<Item = &'a Row>) -> usize {
  rows
    .into_iter()
    .filter(|row| {
      !row.is_pseudo()
        && row
          .get_columns()
          .iter()
          .any(|column| column.boxes.as_ref().is_some_and(typesets_content))
    })
    .count()
}

/// The body rows before the caption (`shown_rows`): those since the last `\endX` took them; a dropped one (`\kill`, an
/// earlier caption's) is gone. The caption's own row counts only when a cell before the caption shows text, a row kept
/// (`\lx@longtable@caption@row`).
fn rows_before_caption() -> usize {
  lookup_alignment()
    .and_then(|stored| {
      stored
        .alignment_cell()
        .map(|cell| shown_rows(cell.borrow().rows()))
    })
    .unwrap_or_default()
}

/// Ask the current alignment for its row's disposition at the row's end.
fn dispose_current_row(disposition: RowDisposition) {
  if let Some(alignment) = lookup_alignment()
    && let Some(cell) = alignment.alignment_cell()
  {
    cell.borrow_mut().set_row_disposition(disposition);
  }
}

/// A caption's row goes with the caption (#534). A note in it, a `\footnote` on the caption (`\caption{…}\footnote{…}\\`),
/// is set after the caption's text, its mark where longtable's caption cell has it (longtable.sty:476 `\LT@makecaption`;
/// 2201.11330, lost with the row). Any other content goes with the row, counted by a Warning: text before the caption
/// (`\begin{longtable*}{lc}[t]`'s stray `[t]`, 1009.4206) or after it (1903.09068's "."; a nested tabular, RED
/// longtable_caption_then_a_nested_tabular_red, GA4C). The caption's cell is a `\multicolumn` (`\LT@mcol`), so the
/// column template's own text (`r@{.}`'s ".", 1111.5166) is not printed and not counted.
fn caption_row_notes(row: &Row) {
  // (the notes the cells hold, inside a `p` column's box too; the text of what else shows)
  fn shown(d: &Digested, out: &mut Vec<Digested>, text: &mut String) {
    match d.data() {
      DigestedData::List(list) => list.borrow().boxes.iter().for_each(|b| shown(b, out, text)),
      DigestedData::Whatsit(w) => {
        let w_ref = w.borrow();
        let cs_name = w_ref.get_definition().get_cs_name().to_string();
        if cs_name.starts_with("\\lx@note") {
          out.push(d.clone());
        } else if cs_name == "\\lx@tabular@p@"
          && let Some(Some(body)) = w_ref.get_args().get(2)
        {
          shown(body, out, text);
        } else if typesets_content(d) {
          text.push_str(&d.to_string());
        }
      },
      _ if typesets_content(d) => text.push_str(&d.to_string()),
      _ => {},
    }
  }
  let mut notes = Vec::new();
  let mut lost = false;
  for column in row.get_columns() {
    if let Some(boxes) = &column.boxes {
      let mut text = String::new();
      shown(boxes, &mut notes, &mut text);
      let template: String = [&column.before, &column.after]
        .into_iter()
        .flatten()
        .flat_map(|tokens| tokens.unlist_ref())
        .filter(|t| matches!(t.get_catcode(), Catcode::LETTER | Catcode::OTHER))
        .map(|t| t.with_str(str::to_owned))
        .collect();
      let text: String = text.split_whitespace().collect();
      lost |= !text.is_empty() && text != template;
    }
  }
  if lost {
    Warn!(
      "unexpected",
      "\\caption",
      "a longtable \\caption's row holds content besides the caption; it is dropped with the row"
    );
  }
  if !notes.is_empty()
    && let Some(Stored::VecDigested(mut captions)) = lookup_value("LONGTABLE_CAPTIONS")
    && let Some(caption) = captions.pop()
  {
    let mut boxes = vec![caption];
    boxes.extend(notes);
    captions.push(List::new(boxes).into());
    assign_value(
      "LONGTABLE_CAPTIONS",
      Stored::VecDigested(captions),
      Some(Scope::Global),
    );
  }
}
