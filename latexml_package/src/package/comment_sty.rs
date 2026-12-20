use latexml_core::tokens::is_parameter_token;

use crate::prelude::*;

LoadDefinitions!({
  //**********************************************************************
  // Define \name and \begin{name} to start an ignored section
  // until \endname or \end{name}, respectively
  let define_excluded: PrimitiveClosure = Rc::new(|mut args: Vec<ArgWrap>| {
    let name = args.remove(0).owned_tokens().unwrap();
    let name_str = name.to_string();
    let begin_mark = format!("\\begin{{{name_str}}}");
    let begin_mark_let = begin_mark.clone();
    let name_clone = name_str.clone();
    DefConstructor!(T_CS!(begin_mark), None, None,
    after_digest => {
      // comment.sty:186-193 reads the body LINE by line with every special
      // made innocent and compares each whole line against `\end{name}`
      // (`\ProcessCommentLine#1^^M{\def\test{#1}\csarg\ifx{End…Test}\test`):
      // only a line that IS `\end{name}` ends the comment — TeX's line
      // reader strips trailing spaces (tex.web §362), so `\end{name}   ` does,
      // while a trailing `%` (innocent, so literal), text
      // before it, or text after it do not, and the comment then runs to the
      // end of the file where pdflatex stops with "File ended while scanning
      // use of \next" (verified on each shape, 2026-09-05). The earlier
      // mid-line detection (OXIDIZED_DESIGN #133, since retracted) showed
      // MORE than pdflatex; we now report TeX's error at EOF instead.
      // An end line indented by spaces or tabs ends it too, as Perl's `/^\s*\Q$endmark\E\s*$/` does
      // (comment.sty.ltxml:30), where pdflatex runs on to the end of the file: a TAB indent ended it in LaTeX until
      // 2024-11, which put TAB in `\dospecials`, and the acmart papers that indent `\end{CCSXML}` lost their whole body
      // to it (2401.14656, 2405.12964, 2411.10188, 2501.06699, 2504.19287; user ruling 2026-10-09: accept both).
      // The terminator is handed to the CURRENT `\end` macro (K3, #199).
      // Guards: `00_tokenize::comment_test` (golden), `06_cluster_bibliography::
      // comment_midline_end_runs_to_eof_like_pdflatex`,
      // `perfect_kernel_gemini::comment_self_terminating_hands_to_end`.
      read_raw_line();    // IGNORE 1st line (after the \begin{$name} !!!
      let nlines = read_comment_lines(&name_clone)?.len();
      note_progress(&s!("[Skipped {name_clone} ({nlines} lines)]"));
      Ok(Vec::new())
    });
    DefMacro!(T_CS!(format!("\\end{{{name_str}}}")), None, Tokens!());
    // (an empty name, `\excludecomment{}` or `\includecomment{}` written by mistake — 2508.09827:687 — names no command
    // of the document, comment.sty's being `\csname\endcsname`: `\<name>` would be read as `\\`, every later line break
    // reading the rest of its line raw, and `\end<name>` would be `\end`)
    if !name_str.is_empty() {
      DefMacro!(T_CS!(format!("\\end{name_str}")), None, Tokens!());
    }
    // comment.sty's own name for the environment (`\csarg\def{#1}`, comment.sty:241-248): a kernel-style `\begin`
    // that looks up only `\<name>` — arabtex's alatex.sty:113 — finds it, where Perl's binding (only `\begin{<name>}`)
    // left "Environment comment undefined" and typeset the comment (KNOWN_PERL_ERRORS #1148; 2104.08110's commented-out
    // figure, 4 missing images).
    // Guard: `perfect_kernel_batch79k::a_comment_under_a_kernel_begin_is_skipped`.
    if !name_str.is_empty() {
      let_i(
        &T_CS!(format!("\\{name_str}")),
        &T_CS!(begin_mark_let),
        None,
      );
    }
    Ok(Vec::new())
  });

  // I don't understand Rust closures enough to figure out how to clone one, so instantiating it
  // twice instead, via a macro
  let define_included: PrimitiveBody = PrimitiveBody::Closure(Rc::new(|mut args: Vec<ArgWrap>| {
    args.reverse(); // we'll be using .pop() from the front
    let name = args
      .pop()
      .unwrap()
      .owned_tokens()
      .expect("expecting a Tokens argument")
      .to_string();
    // comment.sty:249-258 stores the before and after code through `\csarg\def` (Perl's binding copies it raw,
    // KNOWN_PERL_ERRORS #1504)
    let mut before_tokens = match args.pop() {
      Some(arg) => as_def_body(arg.unlist()),
      None => Vec::new(),
    };
    before_tokens.extend([T_CS!("\\lx@comment@lines"), T_BEGIN!()]);
    before_tokens.extend(ExplodeText!(&name));
    before_tokens.push(T_END!());
    let mut after_tokens = match args.pop() {
      Some(arg) => as_def_body(arg.unlist()),
      None => Vec::new(),
    };
    after_tokens.push(T_CS!("\\ignorespaces"));
    // Note that we define the `magic' environment control sequences,
    // but DO NOT do any of the normal environ things, like \begingroup \endgroup!
    DefMacro!(T_CS!(s!("\\begin{{{name}}}")), None, {
      read_raw_line(); // IGNORE 1st line (after the \begin{$name} !!!
      before_tokens.clone()
    });
    DefMacro!(
      T_CS!(s!("\\end{{{name}}}")),
      None,
      Tokens::new(after_tokens)
    );
    // comment.sty's own names (`\csarg\def{#1}`, comment.sty:234-240), as for an excluded comment above, and none for
    // an empty name
    if !name.is_empty() {
      let_i(
        &T_CS!(s!("\\{name}")),
        &T_CS!(s!("\\begin{{{name}}}")),
        None,
      );
      let_i(
        &T_CS!(s!("\\end{name}")),
        &T_CS!(s!("\\end{{{name}}}")),
        None,
      );
    }
    Ok(Vec::new())
  }));

  define_excluded(vec![ArgWrap::Tokens(Tokenize!("comment"))])?;

  // comment.sty:186-215: an included comment's lines go to `\ThisComment`, by default `\WriteCommentLine` (the body in
  // place, the binding's route); a document's `\ThisComment` (comm_test.tex's `countedcomment`) gets each line inside
  // `\ProcessComment`'s group (:183), closed before the cut file is read back (:191).
  DefMacro!("\\lx@comment@lines{}", sub[(name)] {
    if x_equals(&T_CS!("\\ThisComment"), &T_CS!("\\WriteCommentLine")) {
      return Ok(Tokens!(T_CS!("\\ignorespaces")));
    }
    let mut tokens = vec![T_CS!("\\SetUpCutFile"), T_CS!("\\begingroup")];
    for line in read_comment_lines(&name.to_string())? {
      tokens.extend([T_CS!("\\ThisComment"), T_BEGIN!()]);
      tokens.extend(ExplodeText!(&line));
      tokens.push(T_END!());
    }
    tokens.extend([T_CS!("\\endgroup"), T_CS!("\\CloseAndInputCutFile")]);
    Ok(Tokens::new(tokens))
  });

  DefPrimitive!("\\includecomment{}", Some(define_included.clone()));
  DefPrimitive!(
    "\\excludecomment{}",
    Some(PrimitiveBody::Closure(define_excluded))
  );
  DefPrimitive!("\\specialcomment{}{}{}", Some(define_included));
  DefMacro!("\\csarg{}{}", r"\expandafter#1\csname#2\endcsname");
  // comment.sty's own machinery (:170-233, :283-289), for what builds a comment type of its own on it (lwarp.sty:1349-1363
  // `\CommentEndDef`, `\ProcessComment`, `\SetUpCutFile`: tikz-trackschematic and its snippets), and the two types the
  // binding leaves to it, as the file has them (:266-272 `\generalcomment`, `\processcomment`; Perl's binding has none of
  // this, "\CommentEndDef undefined"). `\excludecomment`, `\includecomment`, `\specialcomment` stay the binding's.
  RawTeX!(
    r"\def\makeinnocent#1{\catcode`#1=12 }
\newwrite\CommentStream
\def\DefaultCutFileName{\def\CommentCutFile{comment.cut}}
\DefaultCutFileName
\def\ProcessComment#1{\def\CurrentComment{#1}%
  \begingroup
  \let\do\makeinnocent \dospecials
  \makeinnocent\^^L%
  \endlinechar`\^^M\relax \catcode`\^^M=12\relax \xComment}
{\catcode`\^^M=12 \endlinechar=-1 %
 \gdef\xComment#1^^M{\ProcessCommentLine}
 \gdef\ProcessCommentLine#1^^M{\def\test{#1}
      \csarg\ifx{End\CurrentComment Test}\test
          \edef\next{\endgroup\noexpand\EndOfComment{\CurrentComment}}%
      \else \ThisComment{#1}\let\next\ProcessCommentLine
      \fi \next}
}
\def\SetUpCutFile{\immediate\openout\CommentStream=\CommentCutFile
  \PrepareCutFile}
\def\PrepareCutFile{}
\long\def\WriteCommentLine#1{\immediate\write\CommentStream{\unexpanded{#1}}}
\let\ThisComment\WriteCommentLine
\def\ProcessCutFile{\message{Straight input of \CommentCutFile.}%
  \input{\CommentCutFile}\relax}
\def\CloseAndInputCutFile{\FinalizeCutFile
  \immediate\closeout\CommentStream
  \ProcessCutFile}
\def\FinalizeCutFile{}
\long\def\generalcomment#1#2#3{\message{General comment '#1'}%
  \csarg\def{#1}{\endgroup #2 \relax \SetUpCutFile \ProcessComment{#1}}%
  \csarg\def{After#1Comment}{\CloseAndInputCutFile #3}%
  \CommentEndDef{#1}}
\long\def\processcomment#1#2#3#4{\message{Lines-Processing comment '#1'}%
  \csarg\def{#1}{\endgroup \SetUpCutFile #2\relax
    \ProcessComment{#1}}%
  \csarg\def{After#1Comment}{#3\CloseAndInputCutFile #4}%
  \CommentEndDef{#1}}
\def\EndOfComment#1{\csname After#1Comment\endcsname
  \begingroup\def\@currenvir{#1}\end{#1}}
\def\CommentEndDef#1{{\escapechar=-1\relax
  \csarg\xdef{End#1Test}{\string\\end\string\{#1\string\}}}}"
  );
});

/// The lines of a comment up to a whole line `\end{name}` (the end rule at `define_excluded`), that end handed back to
/// `\end`; at the end of the file TeX's error.
fn read_comment_lines(name: &str) -> Result<Vec<String>> {
  let end_line = format!("\\end{{{name}}}");
  let mut lines = Vec::new();
  while let Some(line) = read_raw_line() {
    if line.trim() == end_line {
      let mut end_tokens = vec![T_CS!("\\end"), T_BEGIN!()];
      end_tokens.extend(ExplodeText!(name));
      end_tokens.push(T_END!());
      unread_expansion(Tokens::new(end_tokens));
      return Ok(lines);
    }
    lines.push(line);
  }
  Error!(
    "unexpected",
    "EOF",
    s!(
      "File ended while scanning use of \\next (no whole-line \\end{{{name}}} closes this {name})"
    )
  );
  Ok(lines)
}

/// Tokens as a `\def` body stores them: `##` is one `#` (tex.web §476; a `\let` copy of `#` by meaning).
fn as_def_body(tokens: Vec<Token>) -> Vec<Token> {
  let mut body = Vec::with_capacity(tokens.len());
  let mut tokens = tokens.into_iter().peekable();
  while let Some(token) = tokens.next() {
    match tokens.next_if(|next| is_parameter_token(&token) && is_parameter_token(next)) {
      Some(second) => body.push(second),
      None => body.push(token),
    }
  }
  body
}
