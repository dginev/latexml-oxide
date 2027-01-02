use std::collections::VecDeque;

use base64::Engine as _;
use latexml_core::common::error::{emit_error, emit_warn};
use rustc_hash::FxHashMap;

use crate::prelude::*;

mod begin_line;
mod colours;
mod escapes;
mod gobble;
mod line_labels;
mod line_numbers;
mod named_ranges;
mod short_inline;
mod written;
pub use begin_line::listing_options_follow;
use escapes::{
  EVALUATE, Escape, EscapeScan, LINE_END, MATH, escape_close, escapes, set_escape,
  without_verbatim_arguments,
};
use line_numbers::Lines;
pub use line_numbers::{lst_first_number, lst_line_number_tokens, lst_shows_lines};

/// Helper to build an invocation without requiring `?` context.
fn invoke(cs: Token, args: Vec<Tokens>) -> Vec<Token> {
  let result: Result<Tokens> = build_invocation(cs, args.into_iter().map(Into::into).collect());
  result.map(|t| t.unlist()).unwrap_or_default()
}

//======================================================================
// Region 1: Preamble (Perl lines 1-33)
// RequireResource, RequirePackage, initial setup
//======================================================================

//======================================================================
// Region 4: Low-level string stuff (Perl lines 276-360)
// Character mapping, lstRescan, readRawString/Lines/File
//======================================================================

/// Perl: $lst_charmapping — maps special chars to TeX control sequences.
pub fn lst_char_mapping(ch: &str, upquote: bool) -> Option<&'static str> {
  match ch {
    "#" => Some("\\#"),
    "$" => Some("\\textdollar"),
    "&" => Some("\\&"),
    "'" => Some(if upquote {
      "\\textquotesingle"
    } else {
      "\\textquoteright"
    }),
    "*" => Some("\\textasteriskcentered"),
    "<" => Some("\\textless"),
    ">" => Some("\\textgreater"),
    "\\" => Some("\\textbackslash"),
    "^" => Some("\\textasciicircum"),
    "_" => Some("\\textunderscore"),
    "`" => Some(if upquote {
      "\\textasciigrave"
    } else {
      "\\textquoteleft"
    }),
    "{" => Some("\\textbraceleft"),
    "}" => Some("\\textbraceright"),
    "%" => Some("\\%"),
    "|" => Some("\\textbar"),
    "~" => Some("\\textasciitilde"),
    _ => None,
  }
}

/// Perl: lstRescan — remap special chars via character mapping.
fn lst_rescan(tokens: Option<Tokens>) -> Option<Tokens> {
  let upquote = lst_get_boolean("upquote");
  tokens.map(|toks| {
    let remapped: Vec<Token> = toks
      .unlist()
      .iter()
      .flat_map(|t| {
        if t.get_catcode() == Catcode::OTHER {
          let ch = t.to_string();
          if let Some(cs) = lst_char_mapping(&ch, upquote) {
            return vec![T_CS!(cs)];
          }
        }
        vec![*t]
      })
      .collect();
    Tokens::new(remapped)
  })
}

/// A tcolorbox listing box's begin-line arguments, read off `rest` (the `\begin` line after
/// `\begin{env}`) into their stand-ins by `tcolorbox_sty::tcb_grab_begin_line`, and the box's
/// options, parked by `\lxtcblistingmode`, resolved again with them. A `!`-leading optional is read
/// only at column 0 of `rest` (xparse `!O`: no space skipping; keytheorems-doc's
/// `\NewTCBListing{keythmscode}{ !O{} }` with `[withpreamble]`), every other one after spaces
/// (jsonparse-doc's `{ s o }` with `[key:storein]`). The parked options are taken exactly once, whether or not an argument follows:
/// a stale value must not re-resolve a later listing environment.
/// Guards: `perfect_kernel_batch56::tcb_bang_leading_optional_reaches_options`,
/// `perfect_kernel_batch59::tcb_listing_begin_line_edge_cases`.
/// Returns the code that follows the arguments; `ends`: does a line hold the listing's end?
fn tcb_begin_line_arguments(
  environment: &str,
  rest: Option<String>,
  ends: impl Fn(&str) -> bool,
) -> Option<String> {
  let pending = lookup_value("tcb_pending_mode_opts");
  AssignValue!("tcb_pending_mode_opts" => Stored::None);
  let rest = rest?;
  let (grabbed, code) = tcolorbox_sty::tcb_grab_begin_line(environment, rest, ends);
  if grabbed && let Some(Stored::Tokens(pending)) = pending {
    let _ = tcolorbox_sty::tcb_resolve_listing_mode(pending);
  }
  code
}

/// The input line a verbatim environment's `\begin` was read on, recorded (locally, `Stored::Int`) by a binding that
/// reads past that line before the body reader runs: fvextra's `\FVExtraReadOArgBeforeVEnv` (fvextra_sty.rs).
pub const VERBATIM_BEGIN_LINE: &str = "verbatim_begin_line";

/// Perl: listingsReadRawLines — read raw lines until \end{$environment}
///
/// OXIDIZED_DESIGN #61: the terminator is matched ANYWHERE in the line, not
/// only at its start. Perl (`listings.sty.ltxml` L316) anchors the regex —
/// `/^\s*\\end\{\Q$environment\E\}(.*?)$/` — so a line like
/// `  </body></html> \end{lstlisting}` never terminates the environment and the
/// reader runs to EOF, swallowing the rest of the document (its `\end{document}`
/// included) with NO error at all. Witness 2605.11619: a complete 54 KB paper
/// silently lost its Conclusion, `\bibliography` and appendix — 1.3 MB of HTML,
/// zero `Error:`, zero references. Same-host Perl reports "No obvious problems"
/// and loses the tail identically, so this is a shared upstream bug
/// (KNOWN_PERL_ERRORS #51, candidate to upstream), not a Rust regression.
///
/// Real `listings` (ground truth: pdflatex) accepts it — it renders `hello world`
/// as the final listing line and continues with the document. So the text BEFORE
/// the terminator becomes the last line, and the text AFTER is unread, exactly
/// as Perl already does for the trailing part.
pub fn listings_read_raw_lines(environment: &str) -> String {
  read_raw_lines_scanned(environment, None, BeginLineScanner::Listings, true).text
}

/// What a listing's reader read.
struct RawLines {
  text:    String,
  /// Its `\end{environment}` is read, or the input over: an `\end` an escape or an enclosing environment ends it with is not.
  own_end: bool,
}

/// [`listings_read_raw_lines`] for a tcolorbox listing box, which copies its body to a file unread, so that no escape opens
/// in it ([`BeginLineScanner::Verbatim`]).
pub fn verbatim_copy_raw_lines(environment: &str) -> String {
  let scanner = BeginLineScanner::Verbatim { begin_line: None };
  read_raw_lines_scanned(environment, None, scanner, false).text
}

/// [`listings_read_raw_lines`] for piton's body, in which no escape opens: piton knows no listings key.
pub fn listings_copy_raw_lines(environment: &str, outer_env: Option<&str>) -> String {
  read_raw_lines_scanned(environment, outer_env, BeginLineScanner::Listings, false).text
}

/// Whose scanner reads what is left of the `\begin` line before the body, and so how text found there is reported.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BeginLineScanner {
  /// listings: dropped with its Warning (listings.sty:2142-2145 `\lstenv@DroppedWarning`).
  Listings,
  /// fancyvrb's `\FV@BeginScanning` (fancyvrb.sty:365-376), under minted: discarded with `\FV@BadBeginError`'s Error.
  /// `reads_options`: a `[` opening the rest (after spaces) starts options, as `\FV@Environment`'s `\@ifnextchar[`
  /// reads them for fvextra's `VerbatimBuffer` (fancyvrb.sty:93-98; minted 3); minted 2's `VerbatimOut`, given its
  /// options already (minted2.sty:1133), scans them as text.
  FancyVrb { reads_options: bool },
  /// verbatim's `\verbatim@start` (verbatim.sty:107-112), under tcolorbox (`\tcbverbatimwrite`, tcolorbox.sty:2726-2735):
  /// what follows the box's arguments is the body's first line, and the body may end in it (2512.01295). `begin_line`: the
  /// number of the `\begin` line, where the caller knows it.
  Verbatim { begin_line: Option<i64> },
}

/// [`listings_read_raw_lines`] for a minted body, whose begin line fancyvrb scans ([`BeginLineScanner::FancyVrb`]).
pub fn fancyvrb_read_raw_lines(environment: &str, reads_options: bool) -> String {
  let scanner = BeginLineScanner::FancyVrb { reads_options };
  read_raw_lines_scanned(environment, None, scanner, false).text
}

/// The environment a listing's command `\name` stands in, by `\@currenvir`, when it is not `{name}`: listings asks the same,
/// `\ifx\@currenvir\lstenv@name` (listings.sty:2161, :2211).
fn lst_enclosing_environment(name: &str) -> Result<Option<String>> {
  let current = do_expand(T_CS!("\\@currenvir"))?.to_string();
  Ok((current != name && !current.is_empty()).then_some(current))
}

/// Is an environment `{name}` open that `\begin{name}` began by running `\name` (`begin_runs_command`)?
fn lst_environment_is_open(name: &str) -> bool {
  let end = T_CS!(s!("\\end{{{name}}}"));
  (0..get_frame_depth()).any(|frame| {
    is_value_bound("lx@env@begin@end", Some(frame))
      && matches!(value_in_frame("lx@env@begin@end", frame), Some(Stored::Token(open)) if open == end)
  })
}

/// Does TeX read the body around this point as an argument, its line ends then spaces, where our binding reads it from
/// the file (1902.06950)? By what is set there (amsmath.sty:1566, :1822, :2563; tabularx.sty:91 and its kin; our empheq,
/// empheq.sty:101), by name where nothing is (amsmath.sty:2391, mathtools.sty:618).
fn lst_body_is_collected() -> bool {
  let means = |cs: Token, meaning: Token| is_defined_token(&meaning) && x_equals(&cs, &meaning);
  means(T_CS!("\\tag"), T_CS!("\\tag@in@align"))
    || means(T_CS!("\\verb"), T_CS!("\\TX@verb"))
    || lookup_bool(engine::latex_constructs::DISPLAY_EMPTIES_DF_LABEL)
    || ["split", "multlined"]
      .into_iter()
      .any(lst_environment_is_open)
    || lst_is_in_mbox()
}

/// Is an `\mbox` open around this point? Its argument (latex.ltx:16082) is the one our box commands digest from the file,
/// unread (`HBoxArgContents`, OXIDIZED_DESIGN #188); in an `\hbox` TeX reads the file too.
fn lst_is_in_mbox() -> bool {
  let mbox = T_CS!("\\mbox");
  (0..get_frame_depth()).any(|frame| {
    is_value_bound("groupInitiator", Some(frame))
      && matches!(value_in_frame("groupInitiator", frame), Some(Stored::Token(opener)) if x_equals(&opener, &mbox))
  })
}

fn read_raw_lines_scanned(
  environment: &str,
  outer_env: Option<&str>,
  scanner: BeginLineScanner,
  escapes_open: bool,
) -> RawLines {
  let mut lines = Vec::new();
  // Ignore the remainder of the `\begin{...}` line — real listings drops it —
  // UNLESS the pushback holds a non-space token. An optional-argument probe
  // (`\lstnewenvironment{x}[1][]` → `[Default:]` → `read_non_space`) crosses
  // the newline after `\begin{x}` and unreads the body's first NON-SPACE
  // character; `read_raw_line` then returns pushback + line remainder = the
  // body's REAL first line, and discarding it swallowed line 1 of every such
  // environment (Perl 0.8.8 shares the bug — same-host verified; ~148 TL doc
  // manuals define example environments this way). Space-only pushback (the
  // built-in lstlisting's `if_next` probe unreads the end-of-line SPACE) still
  // means the first raw line is `\begin`-line leftover. OXIDIZED_DESIGN #162.
  //
  // That first line is taken from COLUMN 0 of the mouth's line, not as
  // pushback + remainder: the probe's tokenization had dropped the
  // indentation and every catcode-9 character, so under `\DocInput` (doc.sty
  // `\MakePercentIgnore`) line 1 came back without its `% ` prefix while lines
  // 2+ kept it, and `gobble=2` (lstdoc/forest-doc.sty:32) then ate two real
  // characters of line 1 while the write-file tee re-input lines whose `%`
  // commented out `\end{forest}` (forest-doc: 501 `readBalanced ran out of
  // input` → Fatal). Guard:
  // `perfect_kernel_batch56::forest_docinput_lstenv_writefile_gobbles_doc_percent`.
  let begin = format!("\\begin{{{environment}}}");
  // The listing's END already read as tokens, with its body: a macro's argument (`\parbox{3cm}{\begin{lstlisting}…}`).
  if let Ok(Some(body)) = begin_line::argument_body(
    environment,
    outer_env,
    !matches!(scanner, BeginLineScanner::FancyVrb { .. }),
  ) {
    return RawLines { text: body, own_end: true };
  }
  // fvextra's `\FVExtraReadOArgBeforeVEnv` (a `\newminted` environment, minted.sty:1855-1857) reads the `\begin` line
  // to its end and hands back that line's active end of line (fvextra.sty:496-519): nothing of the line is left. Tested
  // on tokens: an active SPACE (`\obeyspaces`) is the body's own indentation, not the line's end.
  let line_end_only = with_pushback(|pending| {
    let active_eol = |t: &Token| t.get_catcode() == Catcode::ACTIVE && t.get_charcode() == 13;
    pending.iter().any(active_eol)
      && pending
        .iter()
        .all(|t| t.get_catcode() == Catcode::SPACE || active_eol(t))
  })
  .unwrap_or(false);
  let mut ended = false;
  // Is the mouth still on the `\begin` line, an argument probe or none having read from it?
  let on_begin_line = || match scanner {
    BeginLineScanner::Verbatim { begin_line: Some(line) } => {
      i64::from(get_input_locator().from_line) <= line
    },
    BeginLineScanner::Verbatim { begin_line: None } => {
      peek_raw_current_line().is_none_or(|line| line.trim_start().starts_with(&begin))
    },
    _ => false,
  };
  // listings.sty:2211-2217: `\end{name}` alone ends the environment `{name}`; `\name` in another ends at `\endname`, and
  // here also at the `\end` of that other environment or at `\end{name}`, where TeX reads on (OXIDIZED_DESIGN_DIVERGENCES
  // #1643).
  let own_end = s!("\\end{{{environment}}}");
  let command_end = s!("\\end{environment}");
  let mut end_patterns = vec![regex::escape(&own_end)];
  if let Some(outer) = outer_env {
    end_patterns.push(regex::escape(&command_end));
    end_patterns.push(regex::escape(&s!("\\end{{{outer}}}")));
  }
  let end_re = Regex::new(&end_patterns.join("|")).unwrap();
  let mut read_lines: VecDeque<String> = if !line_end_only
    && (!pushback_holds_nonspace() || on_begin_line())
    && matches!(scanner, BeginLineScanner::Verbatim { .. })
  {
    // (a blank rest is no line here; TeX prints one for `\begin{env} ⏎`)
    let rest = read_raw_line();
    ended = rest.is_none();
    tcb_begin_line_arguments(environment, rest, |line| end_re.is_match(line))
      .map(|code| code.split('\n').map(str::to_string).collect())
      .unwrap_or_default()
  } else if pushback_holds_nonspace() && !line_end_only {
    // A begin-line argument the environment's mapping could not consume
    // leaves non-space pushback while the mouth is STILL on the `\begin`
    // line; that line is not content — re-inputting it re-entered the
    // environment without bound (tutodoc, simplebnf, istgame: MemoryBudget
    // fatal, sweep #41). Guard:
    // `perfect_kernel_batch56::tcb_listing_unmapped_begin_line_args_are_absorbed`.
    let line = read_raw_current_line_from_start();
    // Where fvextra recorded the `\begin` line's number (fvextra_sty.rs), a later line is the body's first, whatever
    // it holds (`\begin{pythoncode}%` then a line `\begin{pythoncode}`); otherwise the line's text decides.
    let first_line = match lookup_value(VERBATIM_BEGIN_LINE) {
      Some(Stored::Int(begin_line)) => {
        line.filter(|_| i64::from(get_input_locator().from_line) > begin_line)
      },
      // (or the line of the `\begin{outer}` that ran `\environment`)
      _ => line.filter(|l| {
        let l = l.trim_start();
        !l.starts_with(&begin)
          && !outer_env.is_some_and(|outer| l.starts_with(&s!("\\begin{{{outer}}}")))
      }),
    };
    first_line.into_iter().collect()
  } else {
    // leftover of the \begin line — not content.
    let leftover = read_raw_line();
    // (the reader of the options has reported an input that ended in them)
    ended = leftover.is_none();
    // It is dropped with listings' own warning (listings.sty:2142-2145 `\lstenv@DroppedWarning`).
    // (a listing's options, after a space or not, are read already: `listing_options_follow`; 1606.07935)
    let options = |l: &str| match scanner {
      BeginLineScanner::Listings | BeginLineScanner::Verbatim { .. } => false,
      BeginLineScanner::FancyVrb { reads_options } => {
        reads_options && l.trim_start().starts_with('[')
      },
    };
    let options_after_space = leftover.as_deref().is_some_and(options);
    // A `%` comment is not dropped text (TeX discards it reading the line): only
    // what precedes it counts (`\begin{lstlisting}[language=C] % note`, review probe
    // lst1). The line after a begin-line comment is KEPT as the listing's first line,
    // where pdflatex drops it with this warning (content first; OXIDIZED_DESIGN #521).
    // fancyvrb scans the rest of the line with `%` made other (`\FV@CatCodes`, fancyvrb.sty:118-123, run by `\FV@Scan`, :290-294): a comment there is
    // text too (minted 2 errs naming it, minted 3's `\@ifnextchar[` reads past it and errs naming the next line, which
    // is kept here, content first).
    let dropped = leftover
      .as_deref()
      .map(|l| match scanner {
        BeginLineScanner::Listings if environment == "lstlisting" => {
          begin_line::after_name_argument(strip_tex_comment(l).trim())
        },
        BeginLineScanner::Listings => strip_tex_comment(l).trim(),
        BeginLineScanner::FancyVrb { .. } | BeginLineScanner::Verbatim { .. } => l.trim(),
      })
      .filter(|text| !options_after_space && !text.is_empty());
    match (dropped, scanner) {
      (None, _) | (_, BeginLineScanner::Verbatim { .. }) => {},
      (Some(_), BeginLineScanner::Listings) => Warn!(
        "latex",
        "(Listings)",
        "Package Listings Warning: Text dropped after begin of listing"
      ),
      // fancyvrb.sty:367-376: the text is discarded with an Error naming it and the environment (`\FV@EnvironName`).
      (Some(text), BeginLineScanner::FancyVrb { .. }) => emit_error(
        "latex",
        "(FancyVerb)",
        &latexml_core::generate_message!(s!(
          "FancyVerb Error: Extraneous input `{text}' between \\begin{{{environment}}}[<key=value>] and line end"
        )),
      ),
    }
    VecDeque::new()
  };
  let mut escapes = EscapeScan::new(escapes_open);
  let mut own_end_read = true;
  while let Some(line) = read_lines.pop_front().or_else(read_raw_line) {
    let end = end_re.find(&line).map(|m| {
      // An enclosing environment's `\end` is still to be read.
      let is_outer = outer_env.is_some()
        && m.as_str() != command_end
        && (m.as_str() != own_end || lst_environment_is_open(environment));
      (m.start(), if is_outer { m.start() } else { m.end() })
    });
    if let Some(terminator) = escapes.terminator(&line, end) {
      // Whitespace-only text before the terminator is the ordinary
      // `\end{lstlisting}`-on-its-own-line case: contributes no listing line.
      if !terminator.before.trim().is_empty() {
        lines.push(terminator.before);
      }
      own_end_read = end.is_some_and(|(start, rest)| rest > start && rest == terminator.rest);
      let rest = &line[terminator.rest..];
      ended = true;
      if rest.trim().is_empty() {
        unread_one(T_CR!());
      } else if !restore_raw_line_rest(rest)
        && let Ok(mouth) = Mouth::new(rest, None)
      {
        open_mouth(mouth, true);
      }
      break;
    }
    lines.push(line);
  }
  if !ended {
    // (TeX: "job aborted, no legal \end found")
    let end = s!("\\end{{{environment}}}");
    emit_error(
      "expected",
      &end,
      &latexml_core::generate_message!(s!(
        "the input ended before {end}, so the rest of it is this listing's code"
      )),
    );
  }
  RawLines {
    text:    lines.join("\n"),
    own_end: own_end_read,
  }
}

/// `\name` and `\endname`, which LaTeX's `\begin{name}` and `\end{name}` run (listings.sty:2199-2205; global there). `read`
/// is a private macro: one expansion of `\name` reads no input (etoolbox's `\preto\lstlisting`, 2506.19539). A `\begin{name}`
/// of ours goes, as our `\begin` prefers it to `\name` (`{verbatim}`, 2609.25833).
fn lst_define_environment(name: &str, read: ExpansionBody, scope: Option<Scope>) -> Result<()> {
  let reader = s!("lx@lstenv@read@{name}");
  let options = || Some(NewDefault!(ExpandableOptions, scope => scope));
  def_macro(T_CS!(s!("\\{reader}")), None, read, options())?;
  let mut command = vec![T_CS!("\\def"), T_CS!("\\lstenv@name"), T_BEGIN!()];
  command.extend(ExplodeText!(name));
  command.extend([T_END!(), T_CS!("\\csname")]);
  command.extend(ExplodeText!(&reader));
  command.push(T_CS!("\\endcsname"));
  let define = |cs: Token, body: Vec<Token>| {
    def_macro(
      cs,
      None,
      ExpansionBody::Tokens(Tokens::new(body)),
      options(),
    )
  };
  let start = T_CS!(s!("\\{name}"));
  define(start, command.clone())?;
  define(T_CS!(s!("\\end{name}")), Vec::new())?;
  let (own_begin, own_end) = (T_CS!(s!("\\begin{{{name}}}")), T_CS!(s!("\\end{{{name}}}")));
  let defined = lookup_definition(&start)?;
  let expansion = defined.as_deref().and_then(|d| d.get_expansion());
  if matches!(expansion, Some(ExpansionBody::Tokens(body)) if *body.unlist_ref() == command) {
    for own in [own_begin, own_end] {
      if has_meaning(&own) {
        assign_meaning(&own, Stored::None, scope);
      }
    }
    return Ok(());
  }
  // LaTeXML's lock keeps `\name` (the kernel's `\abstract`, which the paper undefined): `\begin{name}` reads the listing.
  let mut begin = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\lx@setcurrenvir"),
    T_BEGIN!(),
  ];
  begin.extend(ExplodeText!(name));
  begin.push(T_END!());
  begin.extend(command);
  define(own_begin, begin)?;
  define(own_end, vec![T_CS!("\\endgroup")])
}

/// The name an Error about the arguments of `{name}` gives: `\begin{name}`'s, or in an environment of another name `\name`'s.
fn lst_environment_caller(name: &str, outer: Option<&str>) -> Token {
  T_CS!(match outer {
    None => s!("\\begin{{{name}}}"),
    Some(_) => s!("\\{name}"),
  })
}

/// Gives back the `\end{name}` a reader read, for LaTeX's `\end` to run (latex.ltx:15386-15391).
fn lst_unread_end(name: &str) {
  let mut end = vec![T_CS!("\\end"), T_BEGIN!()];
  end.extend(ExplodeText!(name));
  end.push(T_END!());
  unread_expansion(Tokens::new(end));
}

/// In the group of `{name}`, `\endname` becomes the listing's own end (listings.sty:2218), so the end code of a
/// `\renewenvironment{name}{\copy}{\endcopy …}` does not run; here that end is the display's, and `\endname` is empty.
fn lst_own_end_code(name: &str) -> Vec<Token> {
  let end = T_CS!(s!("\\end{name}"));
  if x_equals(&end, &T_CS!("\\@empty")) {
    Vec::new()
  } else {
    vec![T_CS!("\\let"), end, T_CS!("\\@empty")]
  }
}

/// Read a balanced group from a token slice, starting at tokens[*pos].
/// *pos should point to a T_BEGIN token. Returns content tokens (without outer braces).
/// Advances *pos past the closing T_END.
fn read_balanced_group(tokens: &[Token], pos: &mut usize) -> Vec<Token> {
  let mut result = Vec::new();
  if *pos >= tokens.len() || tokens[*pos].get_catcode() != Catcode::BEGIN {
    return result;
  }
  *pos += 1; // skip T_BEGIN
  let mut level = 1i32;
  while *pos < tokens.len() && level > 0 {
    match tokens[*pos].get_catcode() {
      Catcode::BEGIN => {
        level += 1;
        result.push(tokens[*pos]);
      },
      Catcode::END => {
        level -= 1;
        if level > 0 {
          result.push(tokens[*pos]);
        }
      },
      _ => {
        result.push(tokens[*pos]);
      },
    }
    *pos += 1;
  }
  result
}

/// Perl: TokenizeBalanced — the TeX an escape holds (`escapechar`, `escapeinside`, `mathescape`, `texcl`), its groups
/// balanced. listings executes it as TeX where it stands (lstmisc.sty `\lst@DefEsc`), reading it then, so a command
/// in it may change the catcodes of what follows (`%B(col\verb._.idx(j))%`, 1106.5908: tokenized at once, the `_` was a
/// subscript, "Script _ can only appear in math mode"). So the text is kept and read by a mouth of its own when the
/// listing is digested (`\lx@lst@escape`), the balancing braces Perl adds put around it. Guard
/// `perfect_kernel_batch73b::listings_escape_is_read_where_it_runs`. `held`: [`LstContext::held`].
fn tokenize_balanced(text: &str, held: &str) -> Vec<Token> {
  let mut level: i32 = 0;
  let mut opened: i32 = 0;
  for t in mouth::tokenize(TeXString::assembled(without_verbatim_arguments(text))).unlist() {
    match t.get_catcode() {
      Catcode::BEGIN => level += 1,
      Catcode::END => level -= 1,
      _ => {},
    }
    opened = opened.min(level);
  }
  let open = usize::try_from(-opened).unwrap_or(0);
  let close = usize::try_from(level - opened).unwrap_or(0);
  let balanced = s!("{}{text}{}", "{".repeat(open), "}".repeat(close));
  // The conversion's count (a State value, as the escapes it names).
  let id = lookup_int("lx@lst@escapes") + 1;
  assign_value("lx@lst@escapes", Stored::Int(id), Some(Scope::Global));
  assign_value(&s!("lx@lst@escape@{id}"), balanced, Some(Scope::Global));
  invoke(T_CS!("\\lx@lst@escape"), vec![
    Tokens::new(Explode!(id)),
    Tokens::new(Explode!(held)),
  ])
}

/// Perl: listingsReadRawString — read until closing delimiter token.
/// Handles mathescape: within $...$, content is read with normal catcodes
/// and preserved as TeX (backslashes intact). Outside math, CS tokens have \ stripped.
/// Returns UnTeX'd string representation.
///
/// Also returns whether the gullet counted the closing delimiter into the alignment ledger: a pre-tokenized `}` (an
/// argument re-read, `\text{\lstinline{x}}`) keeps its END catcode and `read_token` counted it, a `}` read under the
/// verbatim catcodes is OTHER and was not (see [`settle_verbatim_brace_ledger`]).
///
/// `errs_as_lstinline`: a missing delimiter ends the read with `\lstinline`'s errors (minted's reader keeps its own).
pub fn listings_read_raw_string(
  until: Option<&Token>,
  saved_catcodes: &[(char, Catcode)],
  errs_as_lstinline: bool,
) -> Result<(String, bool)> {
  let mathescape = lst_get_boolean("mathescape");
  // Code that is tokens already loses the space it starts with: `\lst@IfNextCharActive` takes the token after the delimiter
  // as an undelimited argument (listings.sty:113, :1953, :1970). In code still to be read that space is active.
  let drops_first_space = errs_as_lstinline
    && !lst_get_boolean("lx@pygments")
    && (!pushback_is_empty() || lst_body_is_collected());
  let mut inmath = false;
  let mut tokens: Vec<Token> = Vec::new();

  // A `{`-delimited inline listing (`\lstinline{…}`) ends at the BALANCED
  // `}`: listings.sty:1968 `\lst@InlineG` tracks nesting, so
  // `\lstinline{\renewcommand{\fnindent}{1.25em}}` (coolfn, tikz-shields
  // `\mintinline{tex}{\usepackage[…]{…}}`) keeps its inner groups. Perl's
  // reader stops at the first `}` (listings.sty.ltxml:281 "does NOT balance
  // groups") and the trailing real `}` leaked to the stomach. A character
  // delimiter (`|…|`) still matches its first occurrence.
  let brace_delimited = until.is_some_and(|t| t.text == pin!("}"));
  let mut depth: usize = 0;
  let mut close_counted = false;
  // A reader that never meets its delimiter ends where listings' does, with its error, and never silently at the
  // input's end (witness 2409.07642): `\lst@InlineM` at the line's end (listings.sty:1960), `\lst@InlineJ`'s
  // `\lst@temp##1#1` at a `\par` or an unmatched `}` (tex.web §395-396), else at the file's end (§338, fatal there).
  let mut terminated = until.is_none() || !errs_as_lstinline;
  let mut groups: usize = 0;
  while let Ok(Some(token)) = read_token() {
    if let Some(until_tok) = until {
      let cc = token.get_catcode();
      let stop = if inmath || !errs_as_lstinline {
        None
      } else if cc == Catcode::ACTIVE && token.text == pin!("\r") {
        Some((false, "lstinline ended by EOL"))
      } else if cc == Catcode::CS && token.text == pin!("\\par") {
        Some((true, "Paragraph ended before \\lst@temp was complete"))
      } else if cc == Catcode::END && !brace_delimited && groups == 0 {
        Some((true, "Argument of \\lst@temp has an extra }"))
      } else {
        None
      };
      if let Some((reread, message)) = stop {
        Error!("unexpected", "\\lstinline", message, "");
        if reread {
          unread_one(token);
        }
        terminated = true;
        break;
      }
      // (counted only for the unmatched-`}` stop above, which keeps the count from going below 0)
      if errs_as_lstinline && !brace_delimited && !inmath {
        match cc {
          Catcode::BEGIN => groups += 1,
          Catcode::END => groups -= 1,
          _ => {},
        }
      }
      // Perl `listings.sty.ltxml:291` matches by string only —
      // `last if $until and $token->getString eq $until->getString;`.
      // The verbatim catcode switch makes the `until` delimiter's
      // catcode (e.g. END for `}`) differ from the body's reading
      // catcode (OTHER), so a strict (text, code) match would never
      // trigger and the body greedily consumes input. Match on
      // interned text identity alone, mirroring Perl.
      if token.text == until_tok.text {
        if brace_delimited && depth > 0 && !inmath {
          depth -= 1;
        } else {
          close_counted = token.get_catcode() == Catcode::END;
          terminated = true;
          break;
        }
      } else if brace_delimited && !inmath && token.text == pin!("{") {
        depth += 1;
      }
    }
    // Check for mathescape $ toggle. Perl `listings.sty.ltxml:292-293`:
    // entering math restores the saved (normal) catcode table, exiting
    // returns to the verbatim (empty) one. This is what makes `{`/`}` balance
    // and `\{`/`\}` read as CS tokens *only within* the mathescape'd `$…$`.
    if mathescape && token.text == pin!("$") {
      inmath = !inmath;
      for &(c, cc) in saved_catcodes {
        let target = if inmath { cc } else { Catcode::OTHER };
        assign_catcode(c, target, Some(Scope::Local));
      }
      tokens.push(T_OTHER!("$"));
      continue;
    }
    let cc = token.get_catcode();
    if inmath && cc == Catcode::BEGIN {
      // In math mode with {, read balanced group and preserve
      tokens.push(T_BEGIN!());
      if let Ok(balanced) = read_balanced(ExpansionLevel::Off, false, false) {
        tokens.extend(balanced.unlist());
      }
      tokens.push(T_END!());
    } else if !inmath && cc.is_active_or_cs() {
      // Outside math: convert CS tokens to plain text, preserving the backslash
      // In verbatim listing context, \end should appear as literal characters \ e n d
      let name = token.to_string();
      for c in name.chars() {
        tokens.push(CharToken!(c));
      }
    } else {
      tokens.push(token);
    }
  }
  if !terminated {
    Error!(
      "unexpected",
      "\\lstinline",
      "File ended while scanning use of \\lst@temp",
      ""
    );
  }
  // Remove trailing spaces
  while tokens
    .last()
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    tokens.pop();
  }
  // UnTeX: convert tokens to string representation
  let mut result = String::new();
  for t in &tokens {
    let cc = t.get_catcode();
    if cc.is_active_or_cs() {
      // Preserve CS with backslash
      let s = t.to_string();
      result.push_str(&s);
      result.push(' '); // CS names need trailing space for re-tokenization
    } else if cc == Catcode::SPACE {
      // A line end read as a space is one (tex.web §348; the mouth's token says "\n"); none is printed at the start
      // (2012.09112).
      if !(result.is_empty() && (drops_first_space || t.with_str(|s| s == "\n"))) {
        result.push(' ');
      }
    } else {
      result.push_str(&t.to_string());
    }
  }
  result.truncate(result.trim_end().len());
  Ok((result, close_counted))
}

/// Keeps a verbatim brace delimiter out of the alignment ledger. `read_token` counted the opening `{` into
/// `align_group_count` (Gullet.pm:421); the raw reader consumes the matching `}`, which the gullet counted only when it
/// was pre-tokenized (END catcode; a `}` read under the verbatim catcodes is OTHER). Retract the `{` exactly when its
/// `}` went uncounted, so the inline listing leaves the ledger as it found it with every delimiter: retracting it
/// unconditionally left `\text{\lstinline{x}}` in an `align*` cell at −1, and the row's `\\` was never recognised
/// (2609.04372, 29962).
pub fn settle_verbatim_brace_ledger(init: Option<&Token>, close_counted: bool) {
  if init.is_some_and(|t| t.get_catcode() == Catcode::BEGIN) && !close_counted {
    decrement_align_group_count();
  }
}

/// Perl: listingsReadRawFile — read entire file contents as string.
///
/// A file that is nowhere, or that cannot be opened, is Perl's
/// `Error('I/O', $filename, …, "Can't read listings file '$filename'", $!)`
/// (listings.sty.ltxml:322-334); real listings stops with "Package Listings
/// Error: File `x(.ext)' not found" (listings.sty:2074-2086; its `\read\m@ne`
/// at :2090 is an Emergency stop in nonstop mode), and tcolorbox's
/// `\tcbinputlisting` reaches it through `\lstinputlisting`
/// (tcblistings.code.tex:42-53). It was a warning (crossreftools-doc:
/// `labelstuff.tex`, `addcontentslineforlistoflabels.tex`, which the package
/// does not ship). Guard: `package_leads_56::missing_listing_file_is_an_io_error`.
pub fn listings_read_raw_file(file: &str) -> Result<Option<String>> {
  // TeX's file name skips the blanks before it and ends at the first one after it (tex.web §526), so
  // `\lstinputlisting{⏎ examples/simple-correct.c⏎ }` reads `examples/simple-correct.c` (2511.21509; pdflatex
  // finds it). Perl keeps the end-of-line spaces in the name and cannot find the file.
  let filename = file.trim().to_string();
  // A file that exists only in the session's virtual file store — written by
  // `\write` emulations such as tcolorbox's `\tcbverbatimwrite` (the
  // `tcblisting` body goes to `\jobname.listing`, tcblistingscore.code.tex
  // :275-282, and `\lstinputlisting` reads it back, tcblistings.code.tex
  // :42-53), `filecontents`, or `\VerbatimOut` — is read from there, as
  // `\input`/`\openin` already do (content.rs). `find_file` returned the bare
  // key for such a file and the disk read came back empty, so every
  // `listing only` box (sim-os-menus' terminal windows; ~33 low-recall
  // manuals round-trip a listing file) rendered an EMPTY listing at 0
  // errors — Perl, with no virtual store, reports "Can't read listings file".
  if let Some(text) = vfs_read(&filename) {
    return Ok(Some(if text.contains('\r') {
      text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
      text
    }));
  }
  // Perl #2818 (41bd31e8): FindFile(..., noltxml => 1) — when reading a raw file
  // for a listing (\lstinputlisting), never substitute an .ltxml binding for the
  // real source text (Rust spells `noltxml` as `forbid_ltxml`).
  if let Some(path) = find_file(
    &filename,
    Some(FindFileOptions {
      forbid_ltxml: true,
      ..Default::default()
    }),
  ) {
    // `find_file` resolves an extensionless name to the virtual store's key
    // (`snip` → `snip.tex`, content.rs `find_file_aux`), which only the store
    // can read: tutodoc's `\tdoclatexinput{examples-…}` listings (a
    // `filecontents` file, read by `\inputminted`) came out empty.
    if let Some(text) = vfs_read(&path) {
      return Ok(Some(if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
      } else {
        text
      }));
    }
    // Normalize line terminators to bare LF.
    //
    // DIVERGENCE (OXIDIZED_DESIGN #69) — Perl slurps the file verbatim, so a
    // CRLF (or classic-Mac CR) source keeps its `\r`, and every downstream
    // end-of-line test in the listings processor is written against `\n`: the
    // `__NEWLINE__` close test for line comments, the blank-line test in
    // `lst_process_start_line`, the line-skipping loops. A `\r` sitting before
    // the `\n` defeats all of them, so a line comment never terminates and its
    // style bleeds over every following line.
    //
    // TeX itself never sees the CR — its file reader strips the line
    // terminator and appends `\endlinechar` — so normalizing here is what
    // matches the engine we emulate, not a special case.
    //
    // Ground truth, arXiv 2412.04705 (arXiv/html_feedback#6735), whose Python
    // sources are CRLF: pdflatex renders only the `#` line in comment green
    // (measured: 9 green vs 69 black glyph groups), while BOTH LaTeXML engines
    // paint the whole snippet green — Perl identically, so this is a shared
    // upstream bug we are fixing rather than a Rust regression.
    //
    // The bytes are decoded by `decode_input_bytes`, the Mouth's reader for a
    // file with no declared encoding (UTF-8, else each line's Latin-1 image;
    // Perl slurps the bytes undecoded). A declared 8-bit input encoding
    // (cp1251, cp1252) is not applied here. `read_to_string` refused a
    // non-UTF-8 file outright, and a latin1 source came out an EMPTY listing
    // with no diagnostic. Guard:
    // `package_leads_56::latin1_listing_file_is_read`.
    match std::fs::read(&path) {
      Ok(bytes) => {
        let text = mouth::decode_input_bytes(&bytes);
        Ok(Some(if text.contains('\r') {
          text.replace("\r\n", "\n").replace('\r', "\n")
        } else {
          text
        }))
      },
      Err(err) => {
        Error!(
          "I/O",
          filename,
          format!("Can't read listings file '{filename}'"),
          err.to_string()
        );
        Ok(None)
      },
    }
  } else {
    Error!(
      "I/O",
      filename,
      format!("Can't read listings file '{filename}'")
    );
    Ok(None)
  }
}

//======================================================================
// Region 5: KeyVal management helpers (Perl lines 362-537)
// lstActivate, class/word management
//======================================================================

/// Perl: lstUnGroup — strip outer {} if there's only a single group.
fn lst_un_group(tokens: Option<Tokens>) -> Option<Tokens> {
  tokens.map(|toks| {
    let mut t = toks.unlist();
    if t.len() >= 2
      && t
        .first()
        .is_some_and(|tok| tok.get_catcode() == Catcode::BEGIN)
      && t
        .last()
        .is_some_and(|tok| tok.get_catcode() == Catcode::END)
    {
      let mut groups = 0;
      let mut level = 0;
      for tok in t.iter() {
        let cc = tok.get_catcode();
        if cc == Catcode::END {
          level -= 1;
        } else if cc == Catcode::BEGIN {
          if level == 0 {
            groups += 1;
          }
          level += 1;
        }
      }
      if groups == 1 {
        t.pop();
        t.remove(0);
      }
    }
    Tokens::new(t)
  })
}

/// Perl: lstSplit — split comma-separated, strip whitespace and TeX comments.
fn lst_split(stuff: &Option<Tokens>) -> Vec<String> {
  match stuff {
    None => vec![],
    Some(toks) => {
      let mut s = lst_un_group(Some(toks.clone()))
        .map(|t| t.to_string())
        .unwrap_or_default();
      // Strip TeX comments: %...\n
      static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%.*?\n\s*").unwrap());
      let comment_re = &*COMMENT_RE;
      s = comment_re.replace_all(&s, "").to_string();
      // Strip whitespace
      s = s.replace(char::is_whitespace, "");
      s.split(',')
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect()
    },
  }
}

/// Perl: lstDeslash — strip TeX's quoting (leading backslash).
fn lst_deslash(string: &str) -> String {
  let s = string.to_string();
  if let Some(stripped) = s.strip_prefix('\\') {
    stripped.to_string()
  } else {
    s
  }
}

/// Perl: lstRegexp — convert a string of TeX chars to a Perl-compatible regexp.
fn lst_regexp(chars: &str) -> String { regex::escape(&lst_deslash(chars)) }

/// Perl: lst_splitDelimiters — split a delimiter token list into (open, close) parts.
/// The format is `{open}{close}` where the two TeX groups contain the delimiters.
/// First group = open delimiter, second group = close delimiter.
fn lst_split_delimiters(delims: &Tokens) -> (String, String) {
  // Perl listings.sty.ltxml:629 lst_splitDelimiters
  //   my @t  = grep { !Equals($_, T_BEGIN) } $delims->unlist;
  //   my @t1 = ();
  //   if (scalar(@t) == 2) { @t1 = ($t[0]); @t = ($t[1]); }
  //   else {
  //     while (@t && !Equals($t[0], T_END)) { push(@t1, shift(@t)); }
  //     @t = grep { !Equals($_, T_END) } @t; }
  //   return (Tokens(@t1), Tokens(@t));
  // Two-token short-circuit is what handles bare `<>` (open='<', close='>'),
  // which is how the XML language registers its `tag=**[s]<>` delimiter.
  let toks: Vec<Token> = delims
    .unlist_ref()
    .iter()
    .filter(|t| **t != T_BEGIN!())
    .copied()
    .collect();
  let (open_toks, close_toks): (Vec<Token>, Vec<Token>) = if toks.len() == 2 {
    (vec![toks[0]], vec![toks[1]])
  } else {
    let mut it = toks.into_iter();
    let mut open = Vec::new();
    let mut close = Vec::new();
    let mut saw_end = false;
    for t in it.by_ref() {
      if t == T_END!() {
        saw_end = true;
        break;
      }
      open.push(t);
    }
    if saw_end {
      for t in it {
        if t == T_END!() {
          continue;
        }
        close.push(t);
      }
    }
    (open, close)
  };
  let open_str = lst_deslash(&Tokens::new(open_toks).to_string());
  let close_str = lst_deslash(&Tokens::new(close_toks).to_string());
  (open_str, close_str)
}

/// Perl: lstGetLiteral — get string value from LST@key state.
fn lst_get_literal(value: &str) -> String {
  let key = s!("LST@{value}");
  let v = with_value(&key, |s| s.map(|s| s.to_string()).unwrap_or_default());
  // Strip outer {} if present
  if v.starts_with('{') && v.ends_with('}') {
    v[1..v.len() - 1].to_string()
  } else {
    v
  }
}

/// Perl: lstGetBoolean — get boolean from LST@key state.
fn lst_get_boolean(value: &str) -> bool { lst_get_literal(value) == "true" }

/// The skip a listing length key gives (`aboveskip=\medskipamount`, its default, listings.sty:1735-1736), read as
/// `\vspace\lst@aboveskip` reads it (listings.sty:1765); its natural size, none when the key is empty.
fn lst_skip(key: &str) -> Result<Dimension> {
  let value = lst_get_tokens(key);
  if value.is_empty() {
    return Ok(Dimension::new(0));
  }
  let glue = reading_from_mouth(Mouth::new("", None)?, move || {
    unread(value);
    read_glue()
  })?;
  Ok(Dimension::new(glue.value_of()))
}

/// The sides a listing's `frame=` draws (Perl #2820 `%frames`, listings.sty.ltxml:261): a named frame, else its
/// letters (`tb`, `trBL`; listings.sty `\lst@frame`, upper case a double rule); `none`, or no side named, draws none
/// (lstmisc.sty:1387-1399; Perl frames a rectangle, OXIDIZED_DESIGN_DIVERGENCES #1038).
fn lst_frame_sides(frame: &str) -> Option<String> {
  let named = match frame {
    "none" => return None,
    "leftline" => Some("left"),
    "topline" => Some("top"),
    "bottomline" => Some("bottom"),
    "lines" => Some("topbottom"),
    "single" | "shadowbox" => Some("rectangle"),
    _ => None,
  };
  let sides = named.map(str::to_string).unwrap_or_else(|| {
    let lower = frame.to_ascii_lowercase();
    [('t', "top"), ('b', "bottom"), ('l', "left"), ('r', "right")]
      .into_iter()
      .filter(|(letter, _)| lower.contains(*letter))
      .map(|(_, side)| side)
      .collect::<Vec<_>>()
      .join(" ")
  });
  (!sides.is_empty()).then_some(sides)
}

/// A display listing's size as TeX sets it: each source line a line of its own (`\lst@NewLine`,
/// listings.sty:703-705) a strut high, so one `\baselineskip` whatever its glyphs (lstmisc.sty:1630, :1648), a line
/// broken under `breaklines` (lstmisc.sty:1308-1320) as many as its width needs, between `aboveskip` and `belowskip`
/// (listings.sty:1765, :1818); `\linewidth` wide (lstmisc.sty:1285-1286), no depth. Without it the body was measured
/// as one horizontal list, one line, so a tcolorbox (or any measuring box) around a listing was a line high (HF1:
/// 230 of 290 boxed listings in 37 html_feedback papers; 2406.06469, 2604.25850, 2601.23265, 2402.10176, 2311.11482,
/// 2402.07204). Perl has no sizer either and sets every box of the body as a line (Whatsit.pm:252-255,
/// Font.pm:667-682), far too tall. OXIDIZED_DESIGN_DIVERGENCES #462.
fn lst_block_size(whatsit: &Whatsit) -> Result<(Dimension, Dimension, Dimension)> {
  let dimension = |key: &str| match whatsit.get_property(key).as_deref() {
    Some(Stored::Dimension(d)) => d.value_of(),
    _ => 0,
  };
  let breaklines = matches!(
    whatsit.get_property("lst_breaklines").as_deref(),
    Some(Stored::Bool(true))
  );
  // The body's boxes in order, lists opened, and a whatsit holding line markers opened too: a string or comment
  // class group (`\@listingGroup{cls}{…}`) stays open across the lines it spans.
  let mut boxes = Vec::new();
  let mut pending = whatsit
    .get_arg(2)
    .map(|body| body.unlist())
    .unwrap_or_default();
  pending.reverse();
  while let Some(item) = pending.pop() {
    match item.data() {
      DigestedData::List(_) => pending.extend(item.unlist().into_iter().rev()),
      DigestedData::Whatsit(w) if !is_line_marker(&item) && has_line_marker(&item) => {
        // (only the arguments with lines, not the class name)
        let args: Vec<Digested> = w
          .borrow()
          .args
          .iter()
          .flatten()
          .filter(|arg| has_line_marker(arg))
          .flat_map(|arg| arg.unlist())
          .collect();
        pending.extend(args.into_iter().rev());
      },
      _ => boxes.push(item),
    }
  }
  // the control sequence of a whatsit item, and a dimension property of it
  let whatsit_cs = |item: &Digested| match item.data() {
    DigestedData::Whatsit(w) => Some(w.borrow().get_definition().get_cs_name().into_owned()),
    _ => None,
  };
  let metric = |item: &Digested, key: &str| match item.data() {
    DigestedData::Whatsit(w) => match w.borrow().get_property(key).as_deref() {
      Some(Stored::Dimension(d)) => d.value_of(),
      _ => 0,
    },
    _ => 0,
  };
  let font = whatsit.get_font()?.or_else(lookup_font).unwrap_or_default();
  let (mut height, mut width) = (0, 0);
  let mut line: Option<(i64, i64, Vec<Digested>)> = None;
  for item in boxes {
    match whatsit_cs(&item).as_deref() {
      Some("\\@lst@startline") => {
        line = Some((
          metric(&item, "lst_baselineskip"),
          metric(&item, "lst_linewidth"),
          Vec::new(),
        ));
      },
      Some("\\@lst@endline") => {
        let Some((baselineskip, linewidth, content)) = line.take() else {
          continue;
        };
        let mut lines = 1;
        if breaklines && linewidth > 0 {
          let mut options = SymHashMap::default();
          options.insert("mode", Stored::String(pin!("restricted_horizontal")));
          let (w, ..) = font.compute_boxes_size(&content, options)?;
          lines = lines.max((w.value_of() + linewidth - 1) / linewidth);
        }
        height += lines * baselineskip;
        width = width.max(linewidth);
      },
      _ => {
        if let Some((_, _, content)) = line.as_mut() {
          content.push(item);
        }
      },
    }
  }
  let skips = dimension("lst_aboveskip") + dimension("lst_belowskip");
  Ok((
    Dimension::new(width),
    Dimension::new((skips + height).max(0)),
    Dimension::new(0),
  ))
}

/// Whether `item` is a line marker of a listing (`\@lst@startline`, `\@lst@endline`).
fn is_line_marker(item: &Digested) -> bool {
  match item.data() {
    DigestedData::Whatsit(w) => {
      let name = w.borrow().get_definition().get_cs_name().into_owned();
      name == "\\@lst@startline" || name == "\\@lst@endline"
    },
    _ => false,
  }
}

/// Whether a line marker is in `item`: it, or one in its lists and whatsit arguments.
fn has_line_marker(item: &Digested) -> bool {
  is_line_marker(item)
    || match item.data() {
      DigestedData::List(_) => item.unlist().iter().any(has_line_marker),
      DigestedData::Whatsit(w) => w.borrow().args.iter().flatten().any(has_line_marker),
      _ => false,
    }
}

/// Perl: lstGetNumber — get numeric value from LST@key state.
fn lst_get_number(value: &str) -> i64 {
  let key = s!("LST@{value}");
  with_value(&key, |v| match v {
    Some(Stored::Number(n)) => n.value_of(),
    Some(Stored::Tokens(t)) => t.to_string().parse().unwrap_or(0),
    Some(v) => v.to_string().parse().unwrap_or(0),
    None => 0,
  })
}

/// Perl: lstGetTokens — get tokens from LST@key state.
pub(crate) fn lst_get_tokens(value: &str) -> Tokens {
  let key = s!("LST@{value}");
  match lookup_value(&key) {
    Some(Stored::Tokens(t)) => lst_un_group(Some(t)).unwrap_or(Tokens!()),
    _ => Tokens!(),
  }
}

/// Perl: lstClassName — build numbered class name like "keywords2".
fn lst_class_name(class: &str, n: Option<i64>) -> String {
  let mut n = n.unwrap_or(1);
  n += lst_get_number("classoffset");
  if n <= 1 {
    class.to_string()
  } else {
    format!("{class}{n}")
  }
}

/// Adds `value` to the set of tokens `list` holds, locally: a style's keys come again with every `\lstset{style=…}`.
fn lst_add_value_locally(list: &str, value: Token) {
  let mut values = match lookup_value(list) {
    Some(Stored::Tokens(values)) => values.unlist(),
    _ => Vec::new(),
  };
  if !values.contains(&value) {
    values.push(value);
    assign_value(list, Stored::Tokens(Tokens::new(values)), None);
  }
}

/// Perl: lstSetClassStyle — define properties of a styling class.
fn lst_set_class_style(class: &str, style: Option<Tokens>, props: Vec<(&str, &str)>) {
  let map_key = "LST_CLASSES";
  // Get or create the class entry
  if let Some(style_toks) = &style {
    let stylestring = style_toks.to_string().trim().to_string();
    // A style names another class's style only as a bare word, as listings' families do
    // (lstmisc.sty:667 `\lst@InstallFamily k{keywords}{keywordstyle}\bfseries{keywordstyle}`); a control
    // sequence is markup that runs, whatever its name ends in: `identifierstyle=\idstyle` (1907.13012) was taken
    // for a class `\ids` and never ran (KPE #1169).
    static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"style(\d*)$").unwrap());
    if !stylestring.contains('\\') && STYLE_RE.is_match(&stylestring) {
      // If names a style, convert into indirect class reference
      let classref = STYLE_RE.replace(&stylestring, "s$1").to_string();
      // remove explicit styling, both ends: an `end` left from an earlier markup style closed groups no `begin`
      // opened ("Attempt to close boxing group" after every token; KPE #1169)
      let begin_key = s!("{map_key}@{class}@begin");
      assign_value(&begin_key, Stored::None, None);
      let end_key = s!("{map_key}@{class}@end");
      assign_value(&end_key, Stored::None, None);
      // add indirect to class
      let class_key = s!("{map_key}@{class}@class");
      assign_value(&class_key, Stored::String(pin(&classref)), None);
    } else {
      // Otherwise, it's presumably TeX styling, applied as listings.sty:579-585
      // `\lst@OutputToken` does: `{\lst@thestyle{…output…}}`. The inner brace
      // group is the argument of a style whose last macro takes one
      // (`\bfseries\underbar`, Perl #2819 `Tokens($style, T_BEGIN)`); the outer
      // one closes a group the style itself opens: the btHL idiom
      // `\begin{btHighlight}\bgroup\aftergroup\bt@HL@endenv` is closed by the
      // `}` after the argument, which ends the highlight box (2006.16205,
      // 2104.08012; Perl's `begin` lacks the outer `{`, KPE #1166). The matching
      // `}}` is collected by `lst_class_end` (which walks the full class chain).
      let class_key = s!("{map_key}@{class}@class");
      assign_value(&class_key, Stored::None, None);
      let begin_key = s!("{map_key}@{class}@begin");
      let mut begin_toks = vec![T_BEGIN!()];
      begin_toks.extend(style_toks.unlist_ref().iter().copied());
      begin_toks.push(T_BEGIN!());
      assign_value(&begin_key, Stored::Tokens(Tokens::new(begin_toks)), None);
      let end_key = s!("{map_key}@{class}@end");
      assign_value(
        &end_key,
        Stored::Tokens(Tokens::new(vec![T_END!(), T_END!()])),
        None,
      );
    }
  }
  // Set cssclass based on class name
  let cssclass = class.strip_suffix('s').unwrap_or(class).to_string();
  let css_key = s!("{map_key}@{class}@cssclass");
  assign_value(&css_key, Stored::String(pin(&cssclass)), None);

  // Apply extra properties
  for (k, v) in props {
    let prop_key = s!("{map_key}@{class}@{k}");
    assign_value(&prop_key, Stored::String(pin(v)), None);
  }
}

/// Perl listings.sty.ltxml:506-513 lstSetClassWords
///   First delete existing words assigned to $class, then add the new set.
fn lst_set_class_words(class: &str, words: &Option<Tokens>, prefix: Option<&str>) {
  lst_clear_class_words(class, false);
  lst_add_class_words(class, words, prefix);
}

/// Mirrors Perl listings.sty.ltxml:531-537 lstDeleteClass
///   foreach my $word (keys %$wordslist) {
///     delete $$wordslist{$word}{class}
///       if (($$wordslist{$word}{class} || '') eq $class)
///       || (($$wordslist{$word}{class} || '') =~ /^\Q$class\E\d/); }
/// `digit_suffix=true` enables the trailing-digit match (e.g. `class='keywords'`
/// also matches 'keywords1', 'keywords2', …); lstSetClassWords uses only the
/// exact-equals branch (digit_suffix=false).
fn lst_clear_class_words(class: &str, digit_suffix: bool) {
  let words: Vec<String> = match lookup_value("LST_WORD_LIST") {
    Some(Stored::Strings(list)) => list.iter().map(|sym| to_string(*sym)).collect(),
    _ => return,
  };
  for word in &words {
    let key = s!("LST_WORDS@{word}@class");
    let assigned = with_value(&key, |v| v.map(|s| s.to_string()).unwrap_or_default());
    let assigned_str = assigned.as_str();
    let matches = assigned_str == class
      || (digit_suffix
        && assigned_str.starts_with(class)
        && assigned_str[class.len()..]
          .chars()
          .next()
          .is_some_and(|c| c.is_ascii_digit()));
    if matches {
      assign_value(&key, Stored::None, None);
    }
  }
}

/// The key list that undoes what `language={}` leaves of the document's classes: the words of its `emph`s and `texcs`, and a
/// style of its own for the n-th keywords, by default the first's (`\lst@InstallFamily`, lstmisc.sty:543). A key holds its last
/// value only, so the classes are asked. The values stand in braces: a `]` would end the optional argument they go into.
pub fn lst_class_reset() -> String {
  let words = match lookup_value("LST_WORD_LIST") {
    Some(Stored::Strings(list)) => list,
    _ => Rc::from([]),
  };
  let mut classes: Vec<String> = (words.iter())
    .filter_map(|word| {
      let class = with(*word, |word| lookup_value(&s!("LST_WORDS@{word}@class")))?.to_string();
      match class.strip_prefix("emph") {
        Some("") => Some(s!(",emph={{}}")),
        Some(number) => Some(s!(",emph={{[{number}]{{}}}}")),
        None => (class == "texcss").then(|| s!(",texcs={{}}")),
      }
    })
    .collect();
  classes.sort();
  classes.dedup();
  for number in 2..=9 {
    if with_value(&s!("LST_CLASSES@keywords{number}@begin"), |begin| {
      matches!(begin, Some(Stored::Tokens(_)))
    }) {
      classes.push(s!(",keywordstyle={{[{number}]keywordstyle}}"));
    }
  }
  classes.concat()
}

/// Perl: lstAddClassWords — add words to a class.
fn lst_add_class_words(class: &str, words: &Option<Tokens>, prefix: Option<&str>) {
  // Every word given a class, once each: a language's come again with each `language=` (`lst_clear_language`).
  let mut list = with_value("LST_WORD_LIST", |v| match v {
    Some(Stored::Strings(v)) => v.to_vec(),
    _ => Vec::new(),
  });
  let listed = list.len();
  for mut word in lst_split(words) {
    if let Some(pfx) = prefix {
      word = format!("{pfx}{word}");
    }
    let key = s!("LST_WORDS@{word}@class");
    // Only set if not already in a class
    if with_value(&key, |v| v.is_none()) {
      assign_value(&key, Stored::String(pin(class)), None);
      let word = pin(&word);
      if !list.contains(&word) {
        list.push(word);
      }
    }
  }
  if list.len() > listed {
    assign_value("LST_WORD_LIST", Stored::Strings(list.into()), None);
  }
}

/// Perl: lstDeleteClassWords — remove words from a class.
fn lst_delete_class_words(class: &str, words: &Option<Tokens>, prefix: Option<&str>) {
  let word_list = lst_split(words);
  for mut word in word_list {
    if let Some(pfx) = prefix {
      word = format!("{pfx}{word}");
    }
    let key = s!("LST_WORDS@{word}@class");
    let matches_class = with_value(&key, |v| v.map(|s| s.eq_text(class)).unwrap_or(false));
    if matches_class {
      assign_value(&key, Stored::None, None);
    }
  }
}

/// Perl listings.sty.ltxml:531-537 lstDeleteClass — delete words belonging to
/// `class` OR `class\d` (e.g. 'keywords' clears 'keywords1', 'keywords2', …).
/// Without this `lstClearLanguage` (called on every `language=` switch) leaves
/// prior keyword sets attached, so later listings highlight stale keywords from
/// previously selected languages.
fn lst_delete_class(class: &str) { lst_clear_class_words(class, true); }

/// listings.sty:1266-1288 `\lst@Delim@delall`, for the plain `string=`/`comment=` (no `type_`) and for
/// `deletestring=[<type>]`/`deletecomment=[<type>]`: it deletes each delimiter whose handler's name holds
/// `\lst@<Kind>` or `\lst@<Kind>DM@<type>`. So the key's kind decides, not the delimiter's style (a `moredelim`
/// styled `[commentstyle]` stays), and the type test is a prefix test: `[b]` also deletes `[bd]`, `[d]` also `[db]`.
fn lst_delete_delimiters_of_kind(kind: &str, type_: Option<&str>) {
  // An empty type names `\lst@String@`, which no handler's name holds.
  if type_.is_some_and(str::is_empty) {
    return;
  }
  lst_delete_delimiters_if(|open_key| {
    let kind_matches = with_value(&s!("LST_DELIM@{open_key}@kind"), |v| {
      v.is_some_and(|v| v.eq_text(kind))
    });
    kind_matches
      && type_.is_none_or(|type_| {
        with_value(&s!("LST_DELIM@{open_key}@type"), |v| {
          v.is_some_and(|v| v.starts_with_text(type_))
        })
      })
  });
}

/// Delete every registered delimiter whose open key `pred` accepts.
fn lst_delete_delimiters_if(pred: impl Fn(&str) -> bool) {
  // One token per open delimiter (`lst_add_delimiter`); the list's text runs them together.
  let open_keys: Vec<String> = match lookup_value("LST_DELIM_KEYS") {
    Some(Stored::Tokens(keys)) => keys.unlist_ref().iter().map(ToString::to_string).collect(),
    _ => Vec::new(),
  };
  for open_key in open_keys.iter().filter(|open_key| pred(open_key)) {
    lst_clear_delimiter(open_key);
  }
}

/// Unset every key `lst_add_delimiter` sets for the delimiter `open_key` opens.
fn lst_clear_delimiter(open_key: &str) {
  for key in [
    "class",
    "open",
    "close",
    "recursive",
    "invisible",
    "nested",
    "m",
    "quoted",
    "column",
    "type",
    "kind",
    "entry",
  ] {
    assign_value(&s!("LST_DELIM@{open_key}@{key}"), Stored::default(), None);
  }
}

/// `deletestring` / `deletecomment`: `[<type>]` alone deletes every delimiter of that type
/// (`lst_delete_delimiters_of_kind`), `[<type>]<delim>` each delimiter whose whole entry is the key's
/// (listings.sty:1258-1265 `\lst@Delim@del`; [`lst_delimiter_entry`]).
fn lst_delete_delimiter_of(kind: &str, type_: &str, delims: Option<Tokens>) {
  let type_ = type_.trim();
  let Some(delims) = delims.filter(|delims| !delims.is_empty()) else {
    return lst_delete_delimiters_of_kind(kind, Some(type_));
  };
  let (invisible, type_) = lst_delimiter_type(type_);
  let entry = lst_delimiter_entry(kind, &type_, invisible, &delims);
  lst_delete_delimiters_if(|open_key| {
    with_value(&s!("LST_DELIM@{open_key}@entry"), |v| {
      v.is_some_and(|v| v.eq_text(&entry))
    })
  });
}

/// A delimiter key's type: whether it names an invisible delimiter (`[is]`), and the type without its `i`.
/// listings strips a leading `i` (listings.sty `\lst@Delim@args`); Perl (listings.sty.ltxml:569-570) a
/// trailing one too, and has no `[if]`.
fn lst_delimiter_type(type_str: &str) -> (bool, String) {
  let base_types = ["bd", "b", "d", "l", "f", "s", "n"];
  let invisible = base_types
    .iter()
    .any(|bt| type_str == format!("{bt}i") || type_str == format!("i{bt}"));
  let mut type_clean = type_str.to_string();
  if invisible && let Some(pos) = type_clean.find('i') {
    type_clean.remove(pos);
  }
  (invisible, type_clean)
}

/// The text `\lst@Delim@del` (listings.sty:1258-1265) compares to delete a delimiter: the key's kind (its handler
/// `\lst@<Kind>DM@<type>`), the type, the visible or invisible handlers and the delimiters as read, an `[f]`
/// comment's `[<n>]` column included; not the style.
fn lst_delimiter_entry(kind: &str, type_clean: &str, invisible: bool, delims: &Tokens) -> String {
  let delims = match type_clean {
    "s" | "n" => {
      let (open, close) = lst_split_delimiters(delims);
      s!("{open}\u{1}{close}")
    },
    _ => lst_deslash(&lst_un_group(Some(delims.clone())).unwrap().to_string()),
  };
  s!("{kind}\u{1}{type_clean}\u{1}{invisible}\u{1}{delims}")
}

/// A fixed-column comment's `[<n>]<delim>` (lstmisc.sty:191-193, `\lst@CommentDM@f`): the column (default 0) and
/// the delimiter.
fn lst_fixed_column(delims: &str) -> (i64, &str) {
  if let Some(rest) = delims.strip_prefix('[')
    && let Some((column, delim)) = rest.split_once(']')
    && let Ok(column) = column.trim().parse()
  {
    (column, delim)
  } else {
    (0, delims)
  }
}

/// Perl: lstClearLanguage (Perl clears 'textcs', not 'texcss'). Every delimiter with a kind goes (listings.sty:1178
/// empties `\lst@DefDelims`); an escape has none and stays. Perl deletes only comment- and string-styled ones
/// (listings.sty.ltxml:635-640).
fn lst_clear_language() {
  lst_delete_class("keywords");
  lst_delete_class("otherkeywords");
  lst_delete_class("endkeywords");
  lst_delete_class("directives");
  lst_delete_class("textcs"); // Note: Perl typo? texcs uses class 'texcss', not 'textcs'
  lst_delete_delimiters_if(|open_key| {
    with_value(&s!("LST_DELIM@{open_key}@kind"), |kind| kind.is_some())
  });
}

//======================================================================
// Region 6: Delimiter parsing (Perl lines 539-650)
//======================================================================

/// Perl: lstAddDelimiter — add a delimiter (comment, string, etc) definition.
fn lst_add_delimiter(
  kind: &str,
  type_str: &str,
  style: &str,
  delims: Option<Tokens>,
  recursive: bool,
) {
  // Perl: $invisible = ($type =~ /^(?:bd|b|d|l|s|n)i$/) || ($type =~ /^i(?:bd|b|d|l|s|n)$/);
  // Only strip 'i' from specific invisible marker patterns, not from type names like "directive"
  let (invisible, type_clean) = lst_delimiter_type(type_str);

  let delim_str = delims
    .as_ref()
    .map(|d| lst_un_group(Some(d.clone())).unwrap().to_string())
    .unwrap_or_default();

  let mut kind_override: Option<String> = None;
  // The column a fixed-column comment opens in (`[f]`).
  let mut column: Option<i64> = None;
  // Compute open, close, close_re, and quoted pattern.
  // NOTE: Rust's `regex` crate does NOT support lookbehinds (?<!...).
  // Instead we use `quoted` patterns (matching Perl's approach) to consume escaped
  // delimiters before the close_re can match them.
  let (open_str, close_str, close_re, quoted) = match type_clean.as_str() {
    "l" => {
      // Line: close is till end of line
      // Perl: $closere = "(?=\n)" — lookahead not supported by regex crate.
      // Use sentinel "__NEWLINE__" for special zero-width handling.
      let open = lst_deslash(&delim_str);
      (
        open,
        String::new(),
        "__NEWLINE__".to_string(),
        String::new(),
      )
    },
    "f" => {
      // Fixed column (lstmisc.sty:191-200, `\lst@CommentDM@f`): a line comment opening only in column `[n]`
      // (default 0), as in Fortran 77's `morecomment=[f]C`.
      let (col, delim) = lst_fixed_column(&delim_str);
      column = Some(col);
      (
        lst_deslash(delim),
        String::new(),
        "__NEWLINE__".to_string(),
        String::new(),
      )
    },
    "s" | "n" => {
      // String/Nested: different open & close delimiters
      // Use Perl-like token-level splitting for proper brace handling.
      // For type='n' Perl listings.sty.ltxml:583 also sets `$keys{nested} = 1`
      // — registered below as LST_DELIM@<open>@nested so lst_process_internal
      // can re-allow the same open inside a non-recursive nested span.
      if let Some(delim_toks) = &delims {
        let (open, close) = lst_split_delimiters(delim_toks);
        let close_re = regex::escape(&close);
        (open, close, close_re, String::new())
      } else {
        let open = lst_deslash(&delim_str);
        let close_re = regex::escape(&open);
        (open.clone(), open, close_re, String::new())
      }
    },
    "b" => {
      // Balanced: same delim open & close; but not when slashed
      // Perl: $closere = "(?<!\\)$openre"; $quoted = "\\$openre"
      // Rust: no lookbehind; close_re is just the open regex;
      //       quoted handles \<delim> so it's consumed before end_re
      let open = lst_deslash(&delim_str);
      let open_re = lst_regexp(&delim_str);
      let quoted = format!("\\\\{open_re}");
      (open.clone(), open, open_re, quoted)
    },
    "d" => {
      // Doubled: same delim; not when doubled
      // Perl: $closere = "(?<!$openre)$openre(?!$openre)"; $quoted = $openre.$openre
      // Rust: no lookahead/lookbehind; use simple close_re. Doubled delims are consumed
      // by the quoted_re before close_re can match, so simple match is correct.
      let open = lst_deslash(&delim_str);
      let open_re = lst_regexp(&delim_str);
      let quoted = format!("{open_re}{open_re}");
      (open.clone(), open, open_re, quoted)
    },
    "bd" | "db" => {
      // Backslashed or doubled (Perl listings.sty.ltxml:583-587; `db` is lstmisc.sty:116's alias of `bd`):
      // both `\<delim>` and `<delim><delim>` are quoted.
      let open = lst_deslash(&delim_str);
      let open_re = lst_regexp(&delim_str);
      let quoted = format!("\\\\{open_re}|{open_re}{open_re}");
      (open.clone(), open, open_re, quoted)
    },
    "m" => {
      // Matlab-like (lstmisc.sty:117-125, `\lst@StringDM@m`): closes on the same character, unquoted; whether it
      // opens depends on the character before it (`LST_DELIM@<open>@m`, read by `lst_delimiter_opens`).
      let open = lst_deslash(&delim_str);
      let open_re = lst_regexp(&delim_str);
      (open.clone(), open, open_re, String::new())
    },
    "directive" => {
      // Perl: $kind = $type . 's' = "directives"
      kind_override = Some("directives".to_string());
      let open = lst_deslash(&delim_str);
      // Perl: $closere = "(?=\W)" — lookahead not supported by regex crate.
      // Use sentinel "__NONWORD__" for special zero-width handling in lst_process_internal.
      (
        open,
        String::new(),
        "__NONWORD__".to_string(),
        String::new(),
      )
    },
    _ => {
      let open = lst_deslash(&delim_str);
      let open_re = lst_regexp(&delim_str);
      (open.clone(), open, open_re, String::new())
    },
  };

  if !open_str.is_empty() {
    // The key's kind, as listings names the handler (`\lst@String…` even for `morestring=[directive]`).
    let key_kind = kind;
    // Perl: $kind can be overridden by type (e.g. "directive" → "directives")
    let kind = kind_override.as_deref().unwrap_or(kind);

    // Perl: process $style parameter to determine base class name
    // "commentstyle" → "comments", "stringstyle" → "strings", etc.
    static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"style(\d*)$").unwrap());
    let style_re = &*STYLE_RE;
    let base_class = if style_re.is_match(style) {
      style_re.replace(style, "s$1").to_string()
    } else {
      kind.to_string()
    };

    // Perl: $class = $class . ToString($open) . ToString($close)
    let class = format!("{base_class}{open_str}{close_str}");
    // eprintln!("lst_add_delimiter: kind={kind:?} type={type_clean:?} open={open_str:?}
    // close={close_str:?} close_re={close_re:?} class={class:?} base_class={base_class:?}");
    // Store delimiter info in state
    let key_open = s!("LST_DELIM@{open_str}@open");
    let key_close = s!("LST_DELIM@{open_str}@close");
    let key_class = s!("LST_DELIM@{open_str}@class");
    let key_recursive = s!("LST_DELIM@{open_str}@recursive");
    let key_invisible = s!("LST_DELIM@{open_str}@invisible");
    assign_value(
      &key_open,
      Stored::String(pin(regex::escape(&open_str))),
      None,
    );
    assign_value(&key_close, Stored::String(pin(&close_re)), None);
    assign_value(&key_class, Stored::String(pin(&class)), None);
    assign_value(&key_recursive, Stored::Bool(recursive), None);
    // Perl replaces the whole entry (`$$delimlist{$openstring} = {…}`, listings.sty.ltxml:631-632), so a delimiter
    // registered again under another type keeps none of its old keys.
    assign_value(&key_invisible, Stored::Bool(invisible), None);
    // Perl listings.sty.ltxml:583 sets `$keys{nested} = 1` for type='n'.
    assign_value(
      &s!("LST_DELIM@{open_str}@nested"),
      Stored::Bool(type_clean == "n"),
      None,
    );
    assign_value(
      &s!("LST_DELIM@{open_str}@m"),
      Stored::Bool(type_clean == "m"),
      None,
    );
    let column = column.map_or_else(Stored::default, Stored::Int);
    assign_value(&s!("LST_DELIM@{open_str}@column"), column, None);
    // The kind, type and whole entry, for `string=`, `comment=`, `deletestring` and `deletecomment`
    // (`lst_delete_delimiters_of_kind`, `lst_delete_delimiter_of`), and for a new `language=` (`lst_clear_language`).
    assign_value(
      &s!("LST_DELIM@{open_str}@kind"),
      Stored::String(pin(key_kind)),
      None,
    );
    assign_value(
      &s!("LST_DELIM@{open_str}@type"),
      Stored::String(pin(&type_clean)),
      None,
    );
    let entry = delims
      .as_ref()
      .map(|delims| lst_delimiter_entry(key_kind, &type_clean, invisible, delims));
    assign_value(
      &s!("LST_DELIM@{open_str}@entry"),
      entry.map_or_else(Stored::default, |entry| Stored::String(pin(&entry))),
      None,
    );
    let quoted = if quoted.is_empty() {
      Stored::default()
    } else {
      Stored::String(pin(&quoted))
    };
    assign_value(&s!("LST_DELIM@{open_str}@quoted"), quoted, None);
    // Register this delimiter in the delimiter list
    lst_add_value_locally("LST_DELIM_KEYS", T_OTHER!(&open_str));

    // Perl listings.sty.ltxml:596-611: lstSetClassStyle with openTeX/closeTeX.
    // If style is TeX markup (not a style name), it opens the class as listings.sty:579-585 applies a style,
    // `{\lst@thestyle{…}}` (`lst_set_class_style`): `{<style>{` before the open delimiter, `}}` after the close one,
    // so the style's last macro may take the delimited text as its argument and a group the style opens is closed
    // after it (the btHL idiom, `moredelim=**[is][\btHL]{`}{`}`; 2006.16205, 2104.08012). Perl prepends the bare style
    // (`Tokens($styleTeX->unlist, $open)`), KPE #1166.
    let style_is_markup =
      !style_re.is_match(style) && !style.is_empty() && style != "None" && style.contains('\\'); // TeX markup contains backslash
    let mut open_toks = Vec::new();
    if style_is_markup {
      open_toks.push(T_BEGIN!());
      open_toks.extend(mouth::tokenize_internal(TeXString::assembled(style.to_string())).unlist());
      open_toks.push(T_BEGIN!());
    }
    if !invisible {
      open_toks.push(T_OTHER!(&open_str));
    }
    let open_tex = Tokens::new(open_toks);
    let mut close_toks = Vec::new();
    if !invisible && !close_str.is_empty() {
      close_toks.push(T_OTHER!(&close_str));
    }
    if style_is_markup {
      close_toks.extend([T_END!(), T_END!()]);
    }
    let close_tex = Tokens::new(close_toks);

    // Set parent class (Perl: class => $oldclass)
    let class_key = s!("LST_CLASSES@{class}@class");
    assign_value(&class_key, Stored::String(pin(&base_class)), None);
    // Don't set cssclass on artificial class — Perl's regex /^(\w+?)s?$/ won't match
    // class names containing delimiter chars like "comments{}". Let parent chain provide it.
    if !open_tex.is_empty() {
      let begin_key = s!("LST_CLASSES@{class}@begin");
      assign_value(&begin_key, Stored::Tokens(open_tex), None);
    }
    if !close_tex.is_empty() {
      let end_key = s!("LST_CLASSES@{class}@end");
      assign_value(&end_key, Stored::Tokens(close_tex), None);
    }
  }
}

/// Perl: lstSetCharacterClass — set characters as letter/digit/other.
fn lst_set_character_class(class: &str, chars: &Tokens) {
  for ch in chars.unlist_ref() {
    let ch_re = ch.with_str(|ch_str| regex::escape(&lst_deslash(ch_str)));
    // Remove from all classes, then add to target
    for cls in &["letter", "digit", "other"] {
      let key = s!("LST_CHAR@{cls}@{ch_re}");
      assign_value(&key, Stored::None, None);
    }
    let key = s!("LST_CHAR@{class}@{ch_re}");
    assign_value(&key, Stored::Bool(true), None);
  }
}

/// Build literate substitution entries from state.
/// Returns (pattern_string, replacement_tokens, protected_flag) triples.
fn build_literate_entries() -> Vec<(String, Tokens, bool)> {
  let keys: Vec<String> = match lookup_value("LST_LITERATE_KEYS") {
    Some(Stored::Tokens(t)) => t.unlist_ref().iter().map(|tok| tok.to_string()).collect(),
    _ => return Vec::new(),
  };
  let mut entries = Vec::new();
  for pattern in &keys {
    let repl_key = s!("LST_LIT@{pattern}");
    let prot_key = s!("LST_LIT@{pattern}@protected");
    if let Some(Stored::Tokens(replacement)) = lookup_value(&repl_key) {
      let protected = with_value(&prot_key, |v| matches!(v, Some(Stored::Bool(true))));
      entries.push((pattern.clone(), replacement, protected));
    }
  }
  entries
}

/// Build a regex that matches any literate pattern.
/// If `inner_only` is true, only include non-protected patterns.
fn build_literate_re(inner_only: bool) -> Option<Regex> {
  let entries = build_literate_entries();
  let patterns: Vec<String> = entries
    .iter()
    .filter(|(_, _, protected)| !inner_only || !protected)
    .map(|(pat, ..)| regex::escape(pat))
    .collect();
  if patterns.is_empty() {
    None
  } else {
    Regex::new(&format!("^({})", patterns.join("|"))).ok()
  }
}

/// Build a regex character class string from the character table in state.
/// Enumerates all printable ASCII chars and checks if they belong to `class`
/// (letter, digit, or other) via individual `LST_CHAR@{class}@{escaped}` keys.
/// Perl equivalent: `join('', sort keys %{$$characters{$class}})`
fn build_char_class(class: &str) -> String {
  let mut result = String::new();
  // Check all printable ASCII chars (space through tilde)
  for b in 0x20u8..=0x7Eu8 {
    let c = b as char;
    let escaped = regex::escape(&c.to_string());
    let key = s!("LST_CHAR@{class}@{escaped}");
    if with_value(&key, |v| matches!(v, Some(Stored::Bool(true)))) {
      // Escape chars that are special inside regex character classes
      match c {
        ']' | '\\' | '^' | '-' => {
          result.push('\\');
          result.push(c);
        },
        _ => result.push(c),
      }
    }
  }
  // Also check extended chars (128-255) for extendedchars support
  for code in 128u32..=255 {
    if let Some(c) = char::from_u32(code) {
      let escaped = regex::escape(&c.to_string());
      let key = s!("LST_CHAR@{class}@{escaped}");
      if with_value(&key, |v| matches!(v, Some(Stored::Bool(true)))) {
        result.push(c);
      }
    }
  }
  result
}

//======================================================================
// Region 9: The listing parser (Perl lines 1234-1559)
// lstProcess, lstProcess_internal, class begin/end, line constructors
//======================================================================

/// Perl: lstClassBegin — generate opening tokens for a styled class.
/// Collects delimiter chars and styling tokens separately. Delimiter chars
/// come first (in default font), then styling is scoped in a group so
/// it doesn't affect the close delimiter chars from lstClassEnd.
fn lst_class_begin(classname: &str) -> Vec<Token> {
  let mut delim_tokens = Vec::new();
  let mut style_tokens = Vec::new();
  let mut css_classes = Vec::new();

  if classname == "spaces" {
    css_classes.push("space".to_string());
  }

  let mut current_class = Some(classname.to_string());
  let mut is_leaf = true;
  while let Some(ref cname) = current_class {
    // Look up cssclass
    let css_key = s!("LST_CLASSES@{cname}@cssclass");
    if let Some(css) = lookup_value(&css_key) {
      let css_str = css.to_string();
      if !css_str.is_empty() {
        css_classes.push(css_str);
      }
    }
    // Look up begin tokens
    let begin_key = s!("LST_CLASSES@{cname}@begin");
    if let Some(Stored::Tokens(begin)) = lookup_value(&begin_key)
      && let Some(rescanned) = lst_rescan(Some(begin))
    {
      if is_leaf {
        // Leaf class tokens are delimiter chars — emit before styling
        delim_tokens.extend(rescanned.unlist());
      } else {
        // Parent class tokens are styling (e.g. \itshape) — scope in a group
        style_tokens.extend(rescanned.unlist());
      }
    }
    // Follow class chain
    let class_key = s!("LST_CLASSES@{cname}@class");
    current_class = lookup_value(&class_key)
      .map(|v| v.to_string())
      .filter(|s| !s.is_empty());
    is_leaf = false;
  }

  // Deduplicate and sort CSS classes (matching Perl's addSSValues sort behavior)
  let mut seen = rustc_hash::FxHashSet::default();
  let mut deduped: Vec<String> = css_classes
    .iter()
    .filter(|c| seen.insert((*c).clone()))
    .map(|c| format!("ltx_lst_{c}"))
    .collect();
  deduped.sort();
  let css_string = deduped.join(" ");

  let mut result = vec![T_BEGIN!(), T_CS!("\\@listingGroup"), T_BEGIN!()];
  result.extend(ExplodeText!(&css_string));
  result.push(T_END!());
  result.push(T_BEGIN!());
  // Perl: @open built with unshift — parent style before leaf delimiters.
  // Style tokens (e.g. \itshape, \color{green}) apply to delimiters and content.
  result.extend(style_tokens);
  result.extend(delim_tokens);
  result
}

/// Perl: lstClassEnd — generate closing tokens for a styled class.
///   my @close = ();
///   while (my $class = ...) { push(@close, lstRescan($$class{end})->unlist) if $$class{end}; ... }
///   return (@close, T_END, T_END);
/// Walk the whole class chain and collect every class's `end` tokens via push
/// (leaf close-delimiter chars first, then parent styling group-closers — the
/// `T_END` added by #2819's `lstSetClassStyle`). Pre-#2819 only leaf delimiter
/// classes carried an `end`, so collecting the full chain is a no-op extension
/// there; it now also matches the brace group opened in `begin`.
fn lst_class_end(classname: &str) -> Vec<Token> { lst_class_end_with(classname, false) }

/// [`lst_class_end`], leaving out the close delimiter that a delimiter class's `end` starts with
/// (`lst_add_delimiter`) when `drop_close`.
fn lst_class_end_with(classname: &str, mut drop_close: bool) -> Vec<Token> {
  let mut close_tokens = Vec::new();
  let mut current_class = Some(classname.to_string());
  while let Some(ref cname) = current_class {
    let end_key = s!("LST_CLASSES@{cname}@end");
    if let Some(Stored::Tokens(end)) = lookup_value(&end_key) {
      let end = if std::mem::take(&mut drop_close) {
        Tokens::new(end.unlist().into_iter().skip(1).collect())
      } else {
        end
      };
      if let Some(rescanned) = lst_rescan(Some(end)) {
        close_tokens.extend(rescanned.unlist());
      }
    }
    let class_key = s!("LST_CLASSES@{cname}@class");
    current_class = lookup_value(&class_key)
      .map(|v| v.to_string())
      .filter(|s| !s.is_empty());
  }
  let mut result = close_tokens;
  result.push(T_END!());
  result.push(T_END!());
  result
}

/// Main listing parser context
struct LstContext {
  listing:           String,
  lines:             Lines,
  /// The columns each line loses ([`gobble`]).
  gobble:            i64,
  colnum:            i64,
  mode:              String,
  linestart:         Option<usize>,
  emptyfrom:         Option<usize>,
  lsttokens:         Vec<Token>,
  // Regexes for current scope
  id_re:             Option<Regex>,
  delim_re:          Option<Regex>,
  /// The escapes that open where the reader is, then those of a comment and of a string: the same but for minted
  /// (`lst_process`).
  escapes:           Vec<Escape>,
  comment_escapes:   Vec<Escape>,
  string_escapes:    Vec<Escape>,
  /// What is left of the listing where the comment being read ends, so that minted's escape ends in it ([`Self::opens`]).
  comment_end:       Option<usize>,
  quoted_re:         Regex,
  space_token:       Token,
  case_sensitive:    bool,
  // Perl: lsthk@SelectCharTable — literate substitution patterns (TODO: implement processing)
  #[allow(dead_code)]
  literate:          Vec<(String, Tokens, bool)>,
  literate_re:       Option<Regex>,
  literate_inner_re: Option<Regex>,
  /// The last character read leaves `\lst@ifletter` true or `\lst@lastother` one of `)].0123456789}`, so an `[m]`
  /// string delimiter read next opens no string (lstmisc.sty:117-125, `\lst@StringDM@m`).
  m_blocked:         bool,
  /// The invisible comments being read, and the token ranges their escapes print.
  hiding:            usize,
  kept:              Vec<std::ops::Range<usize>>,
  /// An invisible comment opened on this line, so it is no empty line (`\lst@BeginInvisible`'s `\lst@TrackNewLines`).
  flushed:           bool,
  /// Per-listing compiled delimiter regex cache (avoids recompiling on every delimiter occurrence).
  regex_cache:       FxHashMap<String, Option<Regex>>,
  /// The characters with a catcode of listings' own around the listing, and so in its escapes (lstmisc.sty:315 leaves only
  /// the character table's group): the active `^^M` of a display (listings.sty:2118, :2206), and [`SETCATCODES`].
  held:              String,
}

/// The characters `\lst@setcatcodes` (listings.sty:404) reads as a letter and as other. An environment's body is read
/// under it ([`lst_process_environment`]; :2206), an input file is not (:2071).
const SETCATCODES: &str = "@=";

/// Set while the body of a listing environment is processed.
const BODY_IS_ENVIRONMENT: &str = "LISTINGS_BODY_IS_ENVIRONMENT";

impl LstContext {
  /// The tokens that read an escape's `text`. What begins its `close` is active in it (lstmisc.sty:306-308), not held.
  fn escape_tokens(&self, text: &str, close: &str) -> Vec<Token> {
    tokenize_balanced(text, &self.held.replace(|ch| close.starts_with(ch), ""))
  }

  fn cached_regex(&mut self, pattern: &str) -> Option<Regex> {
    if let Some(cached) = self.regex_cache.get(pattern) {
      return cached.clone();
    }
    let compiled = Regex::new(pattern).ok();
    self
      .regex_cache
      .insert(pattern.to_string(), compiled.clone());
    compiled
  }
}

/// Perl: lstProcess — main entry point for processing listing text.
fn lst_process(mode: &str, text: &str) -> Tokens {
  if text.is_empty() || !lst_get_boolean("print") {
    return Tokens!();
  }

  let total_lines = line_numbers::source_lines(text);
  let mut text = text.to_string();
  let gobble = if mode == "inline" {
    0
  } else {
    gobble::columns(&text)
  };
  let named = named_ranges::named_ranges(&mut text, gobble);
  // Strip trailing whitespace if !showlines
  if !lst_get_boolean("showlines") {
    text = text.trim_end().to_string();
  }

  // Build ID regex dynamically from character table in state
  // Perl: join('', sort keys %{$$characters{letter}})
  let letter_chars = build_char_class("letter");
  let digit_chars = build_char_class("digit");
  // Perl: LookupValue('LST@TEXCS') — set when texcs or moretexcs has been used
  let has_texcs = matches!(lookup_value("LST@TEXCS"), Some(Stored::Bool(true)));
  let id_re = if letter_chars.is_empty() {
    None
  } else {
    let id_pattern = if has_texcs {
      format!("\\\\?[{letter_chars}][{letter_chars}{digit_chars}]*")
    } else {
      format!("[{letter_chars}][{letter_chars}{digit_chars}]*")
    };
    Regex::new(&id_pattern).ok()
  };

  // Perl: $LaTeXML::DELIM_RE, $LaTeXML::ESCAPE_RE. An escape is tested before every delimiter ([`escapes::set_escape`]):
  // `escapeinside={\#*}{*}` under Python's `#` comments escapes `#*\label{line:degree}*` (2104.08012; KPE #1167), and
  // `escapeinside=||` under `literate={|}…` runs `|\addred|` (2405.03067).
  let delim_opens = lst_delimiter_patterns();
  let delim_re = if delim_opens.is_empty() {
    None
  } else {
    Regex::new(&format!("^({})", delim_opens.join("|"))).ok()
  };
  // minted (`lx@pygments`) reads escapes as Pygments' LaTeX formatter (pygments/formatters/latex.py `format_unencoded`):
  // `escapeinside` in code, `mathescape` in comments only, in its place; a Haskell `$` stays code (2105.01632). listings
  // reads both everywhere, but `\lstinline` only `mathescape` (lstmisc.sty:341 empties `\lst@DefEsc` in TextStyle).
  let (math, evaluate): (Vec<_>, Vec<_>) = escapes().into_iter().partition(|e| e.kind == MATH);
  let (escapes, comment_escapes, string_escapes) = if lst_get_boolean("lx@pygments") {
    let comment = if math.is_empty() {
      evaluate.clone()
    } else {
      math
    };
    (evaluate, comment, Vec::new())
  } else {
    let all = if mode == "inline" {
      math
    } else {
      [math, evaluate].concat()
    };
    (all.clone(), all.clone(), all)
  };

  let space_token = if lst_get_boolean("showspaces") {
    T_CS!("\\@lst@visible@space")
  } else {
    T_CS!(" ")
  };

  let case_sensitive = lst_get_boolean("sensitive");
  // Perl: if (!$CASE_SENSITIVE) { foreach word (keys %$words) { $$words{uc($word)} =
  // $$words{$word}; } }
  if !case_sensitive && let Some(Stored::Strings(word_list)) = lookup_value("LST_WORD_LIST") {
    for word_sym in word_list.iter() {
      let word = to_string(*word_sym);
      let upper = word.to_uppercase();
      if upper != word {
        let src_class_key = s!("LST_WORDS@{word}@class");
        let dst_class_key = s!("LST_WORDS@{upper}@class");
        if let Some(class_val) = lookup_value(&src_class_key) {
          assign_value(&dst_class_key, class_val, None);
        }
        let src_index_key = s!("LST_WORDS@{word}@index");
        let dst_index_key = s!("LST_WORDS@{upper}@index");
        if let Some(index_val) = lookup_value(&src_index_key) {
          assign_value(&dst_index_key, index_val, None);
        }
      }
    }
  }

  static BASE_QUOTED_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\\\\").unwrap());
  let mut ctx = LstContext {
    listing: text,
    lines: Lines::new(named),
    gobble,
    colnum: 0,
    mode: mode.to_string(),
    linestart: None,
    emptyfrom: None,
    lsttokens: vec![T_BEGIN!()],
    id_re,
    delim_re,
    escapes,
    comment_escapes,
    string_escapes,
    comment_end: None,
    quoted_re: BASE_QUOTED_RE.clone(),
    space_token,
    case_sensitive,
    literate: build_literate_entries(),
    literate_re: build_literate_re(false),
    literate_inner_re: build_literate_re(true),
    m_blocked: false,
    hiding: 0,
    kept: Vec::new(),
    flushed: false,
    regex_cache: FxHashMap::default(),
    held: match mode {
      "inline" => String::new(),
      _ if lookup_bool(BODY_IS_ENVIRONMENT) => s!("\r{SETCATCODES}"),
      _ => "\r".to_string(),
    },
  };

  // In the listing's group, before its styles apply; again here for a caller without the `\lst@Init` bracket
  // (tcolorbox's listings).
  ctx.lsttokens.push(lst_style_hook(mode != "inline"));
  // `\lst@basicstyle` opens the Init hook (listings.sty:1384-1386): the frame has its colour, and finds the colours it
  // defines (jlcode.sty's `\loadthemecolors`, 2208.12879; 2204.08775).
  let basicstyle = lst_get_tokens("basicstyle");
  if !basicstyle.is_empty() {
    ctx.lsttokens.extend(basicstyle.unlist());
    if mode != "inline" {
      ctx.lsttokens.push(T_CS!("\\lx@lst@end@text@line"));
    }
  }
  ctx.lsttokens.extend([
    T_CS!("\\lst@@@set@language"),
    T_CS!("\\lst@@@set@numbers"),
    T_CS!("\\lst@@@set@backgroundcolor"),
    T_CS!("\\lst@@@set@rulecolor"),
  ]);
  if mode != "inline" {
    ctx.lsttokens.push(T_CS!("\\lx@lst@init@labels"));
  }

  // Perl: while ($listing && !&$linetest($linenum)) { skip lines before firstline }
  ctx.lines.skip_hidden(&mut ctx.listing);

  // Perl: AssignValue('LISTINGS_NEEDS_NUMBER' => (($numpos ne 'none') && lstGetBoolean('numberfirstline')))
  assign_value(
    "LISTINGS_NEEDS_NUMBER",
    Stored::Bool(lst_get_boolean("numberfirstline")),
    None,
  );
  if mode != "inline" {
    // Register-level like real listings (`\global\c@lstnumber\lst@firstnumber`,
    // listings.sty L1516) — NOT user-level `\setcounter`, which counter
    // packages wrap (xassoccnt.sty L2553 → its expl3 body runs away into the
    // following `\@lst@startline` at construction time; 518 malformed errors
    // on xassoccnt_doc). Sibling of the `\lx@lst@stepnumber` newline emitter.
    ctx
      .lsttokens
      .extend(invoke(T_CS!("\\lx@lst@setnumber"), vec![Tokens::new(
        ExplodeText!(&ctx.lines.line.number.to_string()),
      )]));
    lst_process_start_line(&mut ctx);
  }

  lst_process_internal(&mut ctx, None, None);

  if mode != "inline" {
    lst_process_end_line(&mut ctx);
  }

  ctx.lines.save_next_number(mode == "inline", total_lines);

  // Remove trailing empty lines.
  // Perl listings.sty.ltxml:1330 does the bare truncation:
  //   @lsttokens = @lsttokens[0 .. $emptyfrom - 1] if $emptyfrom;
  //
  // DIVERGENCE (OXIDIZED_DESIGN #68) — that truncation is UNBALANCED, in Perl
  // too. `$emptyfrom` is the index of the first trailing empty line's
  // `\@lst@startline`, but a delimited class left open by the last *content*
  // line (a string/comment the listing was cut off inside — exactly what
  // `lastline=N` on a longer file does) has its closing `}` tokens sitting in
  // that discarded tail. Dropping them emits a listing body with unclosed
  // groups; `\@@listings@block` then reads its arguments off the end of the
  // DOCUMENT. Perl reports that as "Missing argument {} for \@@listings@block",
  // we reported it as "readBalanced ran out of input" plus a cascade of
  // mode/sectioning errors — both engines lose the snippet.
  // Witness: arXiv 2412.04705 (arXiv/html_feedback#6735), whose
  // `\lstinputlisting[firstline=32,lastline=35]` over CRLF Python sources hit
  // this 7×. Measured discarded tail there:
  //   ["\@lst@startline", "{", "}", "}", "}", "}", "\@lst@endline"]
  // — three of those `}` close groups opened BEFORE the cut.
  //
  // So: truncate as Perl does, then re-close whatever the cut left open. The
  // discarded region is by construction only empty-line markup (it starts at a
  // line with colnum == 0), so nothing visible is lost by closing here.
  // `from > 0` mirrors Perl's `if $LaTeXML::emptyfrom` truthiness guard, which
  // skips index 0. It cannot be reached today (`lsttokens` is seeded with the
  // opening T_BEGIN, so the `linestart` that feeds `emptyfrom` is always >= 1),
  // but truncating to 0 would drop that T_BEGIN and leave the lone T_END pushed
  // below — the very imbalance this block exists to prevent.
  if let Some(from) = ctx.emptyfrom.filter(|from| *from > 0) {
    ctx.lsttokens.truncate(from);
    let mut depth: i64 = 0;
    for token in &ctx.lsttokens {
      match token.get_catcode() {
        Catcode::BEGIN => depth += 1,
        Catcode::END => depth -= 1,
        _ => {},
      }
    }
    // `depth` still counts the opening T_BEGIN this function seeded
    // `lsttokens` with; the T_END pushed below is its partner. Any depth
    // beyond that is a group whose closer was truncated away.
    for _ in 1..depth {
      ctx.lsttokens.push(T_END!());
    }
  }

  ctx.lsttokens.push(T_END!());
  Tokens::new(ctx.lsttokens)
}

fn lst_process_start_line(ctx: &mut LstContext) {
  if ctx.gobble > 0 && !ctx.lines.at_marker() {
    gobble::gobble_line(&mut ctx.listing, ctx.gobble);
  }
  ctx.linestart = Some(ctx.lsttokens.len());
  ctx.flushed = false;
  ctx.lsttokens.push(T_CS!("\\@lst@startline"));
  ctx.lsttokens.push(T_BEGIN!());
  let is_empty = ctx.listing.starts_with('\n') || ctx.listing.is_empty();
  ctx
    .lsttokens
    .extend(lst_line_number_tokens(ctx.lines.line.number, is_empty));
  ctx.lsttokens.push(T_END!());
}

fn lst_process_end_line(ctx: &mut LstContext) {
  if ctx.colnum == 0 && !ctx.flushed {
    if ctx.emptyfrom.is_none() {
      ctx.emptyfrom = ctx.linestart;
    }
  } else {
    ctx.emptyfrom = None;
  }
  ctx.lsttokens.push(T_CS!("\\@lst@endline"));
}

/// Whether the delimiter `open`, read at `column`, opens its span: an `[m]` string not after a letter or one of
/// `)].0123456789}` (`m_blocked`; lstmisc.sty:117-125), an `[f]` comment only in its column (lstmisc.sty:194-200,
/// `\lst@CalcColumn`). Otherwise its characters are read as code.
fn lst_delimiter_opens(open: &str, column: i64, m_blocked: bool) -> bool {
  let matlab = matches!(
    lookup_value(&s!("LST_DELIM@{open}@m")),
    Some(Stored::Bool(true))
  );
  let fixed = match lookup_value(&s!("LST_DELIM@{open}@column")) {
    Some(Stored::Int(fixed)) => Some(fixed),
    _ => None,
  };
  !(matlab && m_blocked) && fixed.is_none_or(|fixed| fixed == column)
}

/// The opening strings of the listing's delimiters as patterns. Perl's lexical order (listings.sty.ltxml:1288) matters: a
/// short one before a longer it begins wins, `<` (an XML tag) before `<!--`, so a stray `<!--` is a tag.
fn lst_delimiter_patterns() -> Vec<String> {
  let mut keys: Vec<String> = match lookup_value("LST_DELIM_KEYS") {
    Some(Stored::Tokens(t)) => t.unlist_ref().iter().map(ToString::to_string).collect(),
    _ => Vec::new(),
  };
  keys.sort();
  (keys.iter())
    .filter_map(|key| match lookup_value(&s!("LST_DELIM@{key}@open")) {
      Some(Stored::String(open)) => Some(to_string(open)),
      _ => None,
    })
    .collect()
}

/// Whether `texcl` makes the comment `open` opens TeX: a visible line comment (lstmisc.sty:298-304), or any that minted's
/// `texcomments` reads (pygments/formatters/latex.py). Perl takes a block comment and a `moredelim` too.
fn lst_comment_is_tex(open: &str) -> bool {
  let key = |key: &str| s!("LST_DELIM@{open}@{key}");
  let is = |name: &str, text: &str| with_value(&key(name), |v| v.is_some_and(|v| v.eq_text(text)));
  lst_get_boolean("texcl")
    && is("kind", "comment")
    && matches!(lookup_value(&key("invisible")), Some(Stored::Bool(false)))
    && (is("close", "__NEWLINE__") || lst_get_boolean("lx@pygments"))
}

/// Takes from `listing` what TeX reads up to `close` ([`escape_close`]), and with it `close`; a line's end stays, to end the
/// line, and closes at the listing's end as well. `None`: it never closes.
fn lst_take_tex(listing: &mut String, close: &str) -> Option<String> {
  let (start, end) = match escape_close(listing, close) {
    Some((start, _)) if close == LINE_END => (start, start),
    None if close == LINE_END => (listing.len(), listing.len()),
    found => found?,
  };
  let rest = listing.split_off(end);
  let mut text = std::mem::replace(listing, rest);
  text.truncate(start);
  Some(text)
}

/// How much of `rest`, the listing after a comment's or string's opening, the span takes up to its `close` and with it;
/// `None`: it never closes.
fn lst_span_len(rest: &str, close: &str) -> Option<usize> {
  match close {
    "__NEWLINE__" => Some(rest.find('\n').unwrap_or(rest.len())),
    _ if close.is_empty() || close.starts_with("__") => None,
    _ => Regex::new(close).ok()?.find(rest).map(|found| found.end()),
  }
}

impl LstContext {
  /// The escape that opens `at` characters into what is left of the listing.
  fn escape_at(&self, at: usize) -> Option<&Escape> {
    (self.escapes.iter())
      .find(|escape| self.listing[at..].starts_with(&escape.open) && self.opens(escape, at))
  }

  /// Whether the `escape` whose opening string stands `at` opens it. In minted one without a close is code, printed: the
  /// close stands before the next string or comment, and for one in a comment before its end (pygments/formatters/latex.py
  /// `_find_safe_escape_tokens`, `_find_escape_tokens`, `format_unencoded`; 2507.09063's `a | grep x`, 1807.03757). Where
  /// the language has control sequences (`texcs`), `\%` is one (pygments/lexers/markup.py `TexLexer`) and opens no comment.
  fn opens(&self, escape: &Escape, at: usize) -> bool {
    if !lst_get_boolean("lx@pygments") {
      return true;
    }
    let text = &self.listing[at + escape.open.len()..];
    let Some((start, end)) = escape_close(text, &escape.close) else {
      return false;
    };
    if let Some(comment_end) = self.comment_end {
      return text.len() - end >= comment_end;
    }
    let Some(delimiters) = &self.delim_re else {
      return true;
    };
    let control_sequences = lookup_bool("LST@TEXCS");
    let mut after_backslash = false;
    !text[..start].char_indices().any(|(offset, ch)| {
      let named = std::mem::take(&mut after_backslash);
      after_backslash = control_sequences && ch == '\\' && !named;
      if named {
        return false;
      }
      let rest = &text[offset..];
      delimiters.find(rest).is_some_and(|open| {
        let rest = &rest[open.end()..];
        let key = |key: &str| lookup_value(&s!("LST_DELIM@{}@{key}", open.as_str()));
        let length = lst_span_len(
          rest,
          &key("close").map(|v| v.to_string()).unwrap_or_default(),
        );
        match key("kind") {
          Some(kind) if kind.eq_text("comment") => length.is_some(),
          // (a quote that does not close on its line, as in `it's`, opens no string)
          Some(kind) if kind.eq_text("string") => {
            length.is_some_and(|length| !rest[..length].contains('\n'))
          },
          _ => false,
        }
      })
    })
  }

  /// How much of the word of `len` bytes at the start of what is left is the word's own: an escape's opening string is no
  /// letter, its character being active (lstmisc.sty:310-314 `\lst@Escape`), so `p@\textbf{X}@` is `p` and an escape.
  fn word_before_escape(&self, len: usize) -> usize {
    (self.escapes.iter())
      .flat_map(|escape| {
        let end = (self.listing).floor_char_boundary(len + escape.open.len().saturating_sub(1));
        self.listing[..end]
          .match_indices(escape.open.as_str())
          .map(|(at, _)| at)
          .filter(|at| (1..len).contains(at) && self.opens(escape, *at))
          .take(1)
      })
      .min()
      .unwrap_or(len)
  }
}

/// Perl: lstProcess_internal — the recursive descent parser.
/// Order matches Perl, but for the escapes: end_re, escapes, literate, delimiters, identifiers, newline, formfeed, whitespace,
/// quoted, default. Returns whether `end_re` closed the span (false: the listing ran out first).
fn lst_process_internal(
  ctx: &mut LstContext,
  end_re: Option<&Regex>,
  outer_class: Option<&str>,
) -> bool {
  // Perl listings.sty.ltxml:1411
  //   my $classname = ($outerclass ? undef : $$words{$lookup}{class} || 'identifiers');
  // When recursing inside a delimited class (string, tag, comment, …) inner
  // identifiers/keywords are emitted as plain tokens — only nested delimiters
  // (e.g. strings inside tags) re-wrap.
  let _ = outer_class;
  let mut prev_listing = String::new();
  // Precompile static regexes
  static NEWLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*?\n").unwrap());
  let newline_re = &*NEWLINE_RE;
  static SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\t ]+").unwrap());
  let space_re = &*SPACE_RE;

  while !ctx.listing.is_empty() {
    // Loop guard — must make progress on every step
    if ctx.listing == prev_listing {
      emit_warn(
        "internal",
        "listings",
        &format!(
          "lstProcess_internal failed to make progress. Content: '{}'",
          &ctx.listing[..ctx.listing.len().min(60)]
        ),
      );
      ctx.listing.clear();
      break;
    }
    prev_listing = ctx.listing.clone();
    // Only an identifier or a character passed through (below) leaves it set for the next read.
    let m_blocked = std::mem::take(&mut ctx.m_blocked);

    // 1. Check end regex (close delimiter)
    // But first: if the end_re would match, check if quoted_re also matches at the same position.
    // If quoted_re matches, the end_re match is spurious (e.g. '' in doubled delimiters).
    // This replaces Perl's lookahead (?!...) in close_re which Rust regex doesn't support.
    if let Some(re) = end_re {
      let re_str = re.as_str();
      if re_str.contains("__NONWORD__") {
        let close = ctx.listing.is_empty()
          || ctx
            .listing
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if close {
          return true;
        }
      } else if re_str.contains("__NEWLINE__") {
        let close = ctx.listing.is_empty() || ctx.listing.starts_with('\n');
        if close {
          return true;
        }
      } else if re_str.contains("__NEVER__") {
        // An invisible line comment: it runs to the end of the listing.
      } else if let Some(m) = re.find(&ctx.listing)
        && m.start() == 0
      {
        // Before closing, check if quoted_re matches (takes priority)
        let is_quoted = ctx.quoted_re.find(&ctx.listing).is_some();
        if !is_quoted {
          ctx.colnum += m.len() as i64;
          ctx.listing = ctx.listing[m.end()..].to_string();
          return true;
        }
      }
    }

    // 2. An escape to TeX (`escapechar`, `escapeinside`, `mathescape`), before all that can print its opening string
    // (`escapes::set_escape`)
    if let Some(escape) = ctx.escape_at(0).cloned() {
      ctx.listing.drain(..escape.open.len());
      ctx.colnum += escape.open.len() as i64;
      let printed_from = ctx.lsttokens.len();
      ctx.lsttokens.extend(lst_class_begin(escape.kind));
      // Perl: TokenizeBalanced($string); its class's end has the closing tokens (`$` for mathescape).
      if let Some(text) = lst_take_tex(&mut ctx.listing, &escape.close) {
        ctx.lines.escape(&text);
        let tokens = ctx.escape_tokens(&text, &escape.close);
        ctx.lsttokens.extend(tokens);
      }
      ctx.lsttokens.extend(lst_class_end(escape.kind));
      if ctx.hiding > 0 {
        ctx.kept.push(printed_from..ctx.lsttokens.len());
      }
      continue;
    }

    // 3. Literate expressions
    // Perl: use LITERATE_INNER_RE inside delimited contexts, LITERATE_RE at top level
    {
      let lit_re = if end_re.is_some() {
        // Inside a delimited context: only non-protected patterns
        ctx.literate_inner_re.as_ref()
      } else {
        ctx.literate_re.as_ref()
      };
      if let Some(re) = lit_re
        && let Some(m) = re.find(&ctx.listing)
      {
        let matched = m.as_str().to_string();
        let end = m.end();
        ctx.listing = ctx.listing[end..].to_string();
        ctx.colnum += matched.len() as i64;
        // Find the replacement tokens for this pattern
        let repl_key = s!("LST_LIT@{matched}");
        if let Some(Stored::Tokens(replacement)) = lookup_value(&repl_key) {
          ctx.lsttokens.push(T_CS!("\\@listingLiterate"));
          ctx.lsttokens.push(T_BEGIN!());
          ctx.lsttokens.extend(replacement.unlist());
          ctx.lsttokens.push(T_END!());
        }
        continue;
      }
    }

    // Delimiters — strings, comments
    if let Some(ref delim_re) = ctx.delim_re.clone()
      && let Some(m) = delim_re.find(&ctx.listing)
      && lst_delimiter_opens(m.as_str(), ctx.colnum, m_blocked)
    {
      let open = m.as_str().to_string();
      ctx.listing = ctx.listing[m.end()..].to_string();
      ctx.colnum += open.len() as i64;

      // Look up delimiter info. An invisible delimiter's characters are dropped at registration (lst_add_delimiter
      // leaves them out of its class's begin and end); an invisible comment is dropped whole below.
      let class_key = s!("LST_DELIM@{open}@class");
      let close_key = s!("LST_DELIM@{open}@close");
      let classname = lookup_value(&class_key)
        .map(|v| v.to_string())
        .unwrap_or_default();
      let mut close_re_str = lookup_value(&close_key)
        .map(|v| v.to_string())
        .unwrap_or_default();
      let mut closed = true;
      let invisible = matches!(
        lookup_value(&s!("LST_DELIM@{open}@invisible")),
        Some(Stored::Bool(true))
      );
      // An invisible comment prints nothing, its line breaks included (lstmisc.sty:185-188, listings.sty:776-786); a
      // `moredelim=[is]` drops only its delimiters (listings.sty:1175). Perl prints it (listings.sty.ltxml:628-629).
      let hidden = invisible
        && with_value(&s!("LST_DELIM@{open}@kind"), |kind| {
          kind.is_some_and(|kind| kind.eq_text("comment"))
        });
      if hidden && close_re_str == "__NEWLINE__" {
        // `\lst@BeginInvisible` drops the `\lst@Lmodetrue` that ends an `[l]` or `[f]` comment at its line's end
        // (lstmisc.sty:189-200), so an `[il]` comment runs to the end of the listing.
        close_re_str = "__NEVER__".to_string();
      }
      let hidden_from = (
        ctx.lsttokens.len(),
        ctx.linestart,
        ctx.emptyfrom,
        ctx.lines.line,
        lookup_value("LISTINGS_NEEDS_NUMBER"),
        ctx.kept.len(),
        ctx.colnum - open.len() as i64,
      );
      if hidden {
        ctx.hiding += 1;
      }

      // Perl: lstProcessPush(lstClassBegin($classname))
      // Note: delimiter chars come from begin/end tokens in lstClassBegin/lstClassEnd
      ctx.lsttokens.extend(lst_class_begin(&classname));

      if lst_comment_is_tex(&open) {
        // Pygments finds a comment's end as code; listings runs it as TeX, where a `%` hides the line's end.
        static LINE_END_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?m)$").unwrap());
        let close = if lst_get_boolean("lx@pygments") {
          if close_re_str == "__NEWLINE__" {
            Some(LINE_END_RE.clone())
          } else {
            ctx.cached_regex(&close_re_str)
          }
        } else {
          None
        };
        let text = match close {
          Some(close) => {
            close
              .find(&ctx.listing)
              .map(|m| (m.start(), m.end()))
              .map(|(start, end)| {
                let text = ctx.listing[..start].to_string();
                ctx.listing.drain(..end);
                text
              })
          },
          None => lst_take_tex(&mut ctx.listing, LINE_END),
        };
        if let Some(text) = text {
          ctx.lines.escape(&text);
          let tokens = ctx.escape_tokens(&text, LINE_END);
          ctx.lsttokens.extend(tokens);
        }
      } else {
        // Otherwise recurse with limited delimiters
        let recursive_key = s!("LST_DELIM@{open}@recursive");
        let is_recursive = matches!(lookup_value(&recursive_key), Some(Stored::Bool(true)));
        if !close_re_str.is_empty() {
          // Sentinel close patterns (for zero-width assertions) use a dummy regex
          // that contains the sentinel as a flag — the actual check happens in step 1.
          let close_re_pattern = if close_re_str.starts_with("__") {
            // Create a regex that will never match normal text but carries the sentinel
            format!("^(__{}__SENTINEL)", close_re_str.trim_matches('_'))
          } else {
            format!("^({close_re_str})")
          };
          if let Some(close_re) = ctx.cached_regex(&close_re_pattern) {
            // Recurse with appropriate delimiter set
            let saved_delim = ctx.delim_re.clone();
            let saved_escapes = ctx.escapes.clone();
            let saved_comment_end = ctx.comment_end;
            let saved_id = ctx.id_re.clone();
            let saved_quoted = ctx.quoted_re.clone();
            let saved_space = ctx.space_token;
            // Perl: local $SPACE = visible when inside string class + showstringspaces
            if classname.starts_with("string") && lst_get_boolean("showstringspaces") {
              ctx.space_token = T_CS!("\\@lst@visible@space");
            }
            if !is_recursive {
              // Perl listings.sty.ltxml:1396-1398
              //   local $DELIM_RE = ($$delim{recursive}
              //     ? $DELIM_RE
              //     : join('|', grep { $_ } $ESCAPE_RE,
              //                            $$delim{nested} && $$delim{open}));
              // For type='n' nested delims we still allow the SAME opener to
              // match recursively (so `{foo {bar} baz}`-style nesting works).
              let nested_key = s!("LST_DELIM@{open}@nested");
              let is_nested = matches!(lookup_value(&nested_key), Some(Stored::Bool(true)));
              match lookup_value(&s!("LST_DELIM@{open}@kind")) {
                Some(kind) if kind.eq_text("comment") => {
                  ctx.escapes = ctx.comment_escapes.clone();
                  ctx.comment_end =
                    lst_span_len(&ctx.listing, &close_re_str).map(|len| ctx.listing.len() - len);
                },
                Some(kind) if kind.eq_text("string") => ctx.escapes = ctx.string_escapes.clone(),
                _ => {},
              }
              ctx.delim_re = match lookup_value(&s!("LST_DELIM@{open}@open")) {
                Some(Stored::String(open)) if is_nested => {
                  ctx.cached_regex(&format!("^({})", to_string(open)))
                },
                _ => None,
              };
              ctx.id_re = None;
            }
            // Perl: local $QUOTED_RE = join('|', grep { $_ } $QUOTED_RE, $$delim{quoted});
            let quoted_key = s!("LST_DELIM@{open}@quoted");
            if let Some(delim_quoted) = lookup_value(&quoted_key) {
              let dq = delim_quoted.to_string();
              if !dq.is_empty() {
                let new_quoted = format!(
                  "^({}|{})",
                  ctx
                    .quoted_re
                    .as_str()
                    .trim_start_matches("^(")
                    .trim_end_matches(')'),
                  dq
                );
                if let Some(re) = ctx.cached_regex(&new_quoted) {
                  ctx.quoted_re = re;
                }
              }
            }
            closed = lst_process_internal(ctx, Some(&close_re), Some(&classname));
            ctx.delim_re = saved_delim;
            ctx.escapes = saved_escapes;
            ctx.comment_end = saved_comment_end;
            ctx.id_re = saved_id;
            ctx.quoted_re = saved_quoted;
            ctx.space_token = saved_space;
          }
        }
      }
      if hidden {
        let (len, linestart, emptyfrom, line, needs_number, kept_from, colnum) = hidden_from;
        // An escape inside it still prints (`\lst@OutputBox` drops only the code's boxes).
        let kept: Vec<Token> = ctx
          .kept
          .drain(kept_from..)
          .flat_map(|range| ctx.lsttokens[range].to_vec())
          .collect();
        ctx.lsttokens.truncate(len);
        ctx.hiding -= 1;
        if ctx.hiding > 0 && !kept.is_empty() {
          ctx.kept.push(len..len + kept.len());
        }
        ctx.lsttokens.extend(kept);
        ctx.linestart = linestart;
        ctx.emptyfrom = emptyfrom;
        let one_line = ctx.lines.line == line;
        // The number counts the lines output, not those its line breaks merge into this one.
        ctx.lines.line.number = line.number;
        // Its characters take no column, and a line break inside it starts the column count again (pdflatex: a tab
        // after `a/*xx*/` reaches column 8, after `a /* x` + `yyy */` it is 8 wide).
        ctx.colnum = if one_line { colnum } else { 0 };
        ctx.flushed = true;
        assign_value(
          "LISTINGS_NEEDS_NUMBER",
          needs_number.unwrap_or_default(),
          None,
        );
        ctx.m_blocked = false;
        continue;
      }
      // Perl: lstProcessPush(invisible ? () : split(//, $close), lstClassEnd($classname))
      // For non-eval: close was consumed by end_re in recursive call; delimiter chars already
      // handled
      // A span the listing ends inside prints no close delimiter: listings prints only the characters it reads.
      let drop_close =
        !closed && !invisible && !close_re_str.is_empty() && !close_re_str.starts_with("__");
      ctx
        .lsttokens
        .extend(lst_class_end_with(&classname, drop_close));
      // listings leaves its string or comment mode with `\lst@lastother` empty (lstmisc.sty `\lst@DelimClose`).
      ctx.m_blocked = false;
      continue;
    }

    // 4. Identifier (word) matching
    if let Some(ref id_re) = ctx.id_re
      && let Some(m) = id_re.find(&ctx.listing)
      && m.start() == 0
    {
      // eprintln!("DEBUG id_re matched: '{}' in '{}'", m.as_str(),
      // &ctx.listing[..ctx.listing.len().min(40)]);
      let length = ctx.word_before_escape(m.end());
      let word = m.as_str()[..length].to_string();
      ctx.listing = ctx.listing[length..].to_string();
      ctx.colnum += word.len() as i64;
      // `\lst@ifletter` is true after a word.
      ctx.m_blocked = true;

      let lookup = if ctx.case_sensitive {
        word.clone()
      } else {
        word.to_uppercase()
      };

      // Look up word class
      // Perl listings.sty.ltxml:1411
      //   my $classname = ($outerclass ? undef : $$words{$lookup}{class} || 'identifiers');
      // Inside a recursive delim wrapper (e.g. the `tags<>` span), inner
      // identifiers and keywords are emitted without their own class wrap.
      let word_class_key = s!("LST_WORDS@{lookup}@class");
      let raw_class = lookup_value(&word_class_key);
      let classname: Option<String> = if outer_class.is_some() {
        None
      } else {
        Some(
          raw_class
            .map(|v| v.to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "identifiers".to_string()),
        )
      };

      // Rescan word characters
      let word_tokens: Vec<Token> = word
        .chars()
        .flat_map(|c| {
          let s = c.to_string();
          if let Some(rescanned) = lst_rescan(Some(Tokens::new(vec![T_OTHER!(&s)]))) {
            rescanned.unlist()
          } else {
            vec![T_OTHER!(&s)]
          }
        })
        .collect();

      // Check for index
      let index_key = s!("LST_WORDS@{lookup}@index");
      if let Some(_index_name) = lookup_value(&index_key) {
        // Index generation (simplified)
      }

      // Perl: if excludeslash, move the "\" outside of the styling
      let mut pre_tokens: Vec<Token> = Vec::new();
      let mut styled_tokens = word_tokens;
      if let Some(ref cname) = classname {
        let excludeslash_key = s!("LST_CLASSES@{cname}@excludeslash");
        let has_excludeslash = match lookup_value(&excludeslash_key) {
          Some(Stored::Bool(true)) => true,
          Some(Stored::String(s)) => with(s, |v| v == "true"),
          _ => false,
        };
        if has_excludeslash && !styled_tokens.is_empty() {
          pre_tokens.push(styled_tokens.remove(0));
        }
      }

      ctx.lsttokens.extend(pre_tokens);
      if let Some(cname) = classname {
        // listings.sty:481 and :579-585: the token being output is in `\lst@token` (its length in `\lst@length`)
        // while its style runs, and `\lst@ResetToken` empties both after it. A style that reads the token
        // (`\expandafter\id@style\the\lst@token\relax`, 1907.13012's identifier colours) found it empty, so its
        // `\relax`-delimited argument ran past the token's group ("Attempt to close boxing group").
        let length = word.chars().count().to_string();
        ctx.lsttokens.push(T_CS!("\\lst@token"));
        ctx.lsttokens.push(T_BEGIN!());
        ctx.lsttokens.extend(word.chars().map(|c| {
          let s = c.to_string();
          if c.is_alphabetic() {
            T_LETTER!(&s)
          } else {
            T_OTHER!(&s)
          }
        }));
        ctx.lsttokens.push(T_END!());
        ctx.lsttokens.push(T_CS!("\\lst@length"));
        ctx
          .lsttokens
          .extend(length.chars().map(|c| T_OTHER!(&c.to_string())));
        ctx.lsttokens.push(T_CS!("\\relax"));
        ctx.lsttokens.extend(lst_class_begin(&cname));
        ctx.lsttokens.extend(styled_tokens);
        ctx.lsttokens.extend(lst_class_end(&cname));
        ctx.lsttokens.extend([
          T_CS!("\\lst@token"),
          T_BEGIN!(),
          T_END!(),
          T_CS!("\\lst@length"),
          T_OTHER!("0"),
          T_CS!("\\relax"),
        ]);
      } else {
        // Perl: outerclass branch — emit identifier tokens without their own
        // class wrap; they live inside the enclosing delim's wrapper.
        ctx.lsttokens.extend(styled_tokens);
      }
      continue;
    }

    // 5. Newline handling
    if let Some(m) = newline_re.find(&ctx.listing) {
      ctx.listing = ctx.listing[m.end()..].to_string();
      if ctx.mode != "inline" {
        lst_process_end_line(ctx);
        // Emit the LOCKED internal step (defined in LoadDefinitions below),
        // not user-level \stepcounter: real listings advances \c@lstnumber
        // at the internals level, so a package wrapping \stepcounter
        // (assoccnt.sty L69 wraps it for associated counters) must NOT see
        // line stepping — its raw wrapper expanding inside the listing
        // constructor leaked #PCDATA into <ltx:listing> (assoccnt manual).
        ctx.lsttokens.push(T_CS!("\\lx@lst@stepnumber"));
        ctx.lines.step();
        ctx.colnum = 0;
        // Perl: while ($listing ne '' && !&$linetest($linenum)) { skip lines }
        if ctx.lines.skip_hidden(&mut ctx.listing) {
          ctx
            .lsttokens
            .extend(invoke(T_CS!("\\lx@lst@setnumber"), vec![Tokens::new(
              ExplodeText!(&ctx.lines.line.number.to_string()),
            )]));
        }
        lst_process_start_line(ctx);
      }
      continue;
    }

    // 6. Formfeed
    if ctx.listing.starts_with('\x0C') {
      ctx.listing = ctx.listing[1..].to_string();
      let ff = lst_get_tokens("formfeed");
      ctx.lsttokens.extend(ff.unlist());
      ctx.colnum += 1;
      continue;
    }

    // 7. Whitespace / tab expansion
    if let Some(m) = space_re.find(&ctx.listing) {
      let s = &ctx.listing[..m.end()];
      let tabsize = lst_get_number("tabsize").max(1);
      let mut n: i64 = 0;
      for c in s.chars() {
        n += if c == ' ' {
          1
        } else {
          tabsize - ((ctx.colnum + n) % tabsize)
        };
      }
      ctx.listing = ctx.listing[m.end()..].to_string();
      ctx.lsttokens.extend(lst_class_begin("spaces"));
      for _ in 0..n {
        ctx.lsttokens.push(ctx.space_token);
      }
      ctx.lsttokens.extend(lst_class_end("spaces"));
      ctx.colnum += n;
      continue;
    }

    // 8. Quoted expressions (e.g. \\)
    {
      let quoted_re = ctx.quoted_re.clone();
      if let Some(m) = quoted_re.find(&ctx.listing) {
        let matched = m.as_str().to_string();
        ctx.listing = ctx.listing[m.end()..].to_string();
        // Perl: lstProcessPush(split(//,$quoted)) — each char goes through rescan
        for c in matched.chars() {
          let ch_str = c.to_string();
          if let Some(rescanned) = lst_rescan(Some(Tokens::new(vec![T_OTHER!(&ch_str)]))) {
            ctx.lsttokens.extend(rescanned.unlist());
          }
        }
        ctx.colnum += matched.len() as i64;
        continue;
      }
    }

    // 9. Default: pass through single character
    if let Some(ch) = ctx.listing.chars().next() {
      ctx.listing = ctx.listing[ch.len_utf8()..].to_string();
      let ch_str = ch.to_string();
      if let Some(rescanned) = lst_rescan(Some(Tokens::new(vec![T_OTHER!(&ch_str)]))) {
        ctx.lsttokens.extend(rescanned.unlist());
      }
      ctx.colnum += 1;
      // `\lst@lastother` is the character's output token: lstmisc.sty:121 lists `)].0123456789` and `}`'s
      // (`\lstum@rbrace`); its `'` never matches, since `'` is printed through `\lst@um'@` (listings.sty:928).
      ctx.m_blocked = matches!(ch, ')' | ']' | '.' | '}' | '0'..='9');
    }
  }
  false
}

/// Perl: lstProcessInline — wraps inline listing in \@listings@inline.
fn lst_process_inline(text: &str) -> Vec<Token> {
  let body = lst_process("inline", text);
  invoke(T_CS!("\\@listings@inline"), vec![body])
}

/// Perl: lstProcessBlock — wraps block listing, stores data. The per-line body
/// tokens are supplied by the caller (the re-parsed path passes
/// `lst_process("block", text).unlist()`; the minted frozencache path passes
/// its Pygments-colored listing lines). `text` still feeds the base64 `data`
/// provenance slot (the true source).
pub fn lst_process_block_with(
  name: Option<Tokens>,
  text: &str,
  processed: Vec<Token>,
) -> (Vec<Token>, Vec<Token>) {
  // Store listing data for base64 encoding
  let c_val = lookup_value("LISTINGS_DATA_COUNTER")
    .map(|v| v.to_string().parse::<i64>().unwrap_or(0))
    .unwrap_or(0)
    + 1;
  assign_value(
    "LISTINGS_DATA_COUNTER",
    Stored::Int(c_val),
    Some(Scope::Global),
  );
  let data_key = s!("LISTINGS_DATA_{c_val}");
  assign_value(&data_key, Stored::String(pin(text)), Some(Scope::Global));

  let mut body_tokens = Vec::new();
  // Invocation of \@@listings@block{counter}{processed}{name}
  let name_tokens = name.unwrap_or(Tokens!());
  body_tokens.extend(invoke(T_CS!("\\@@listings@block"), vec![
    Tokens::new(ExplodeText!(&c_val.to_string())),
    Tokens::new(processed),
    name_tokens,
  ]));

  let mut trailer = Vec::new();
  if let Some(Stored::Tokens(post)) = lookup_value("LISTINGS_POSTAMBLE") {
    trailer.extend(post.unlist());
  }
  // Close the listing's group with the align-neutral implicit closer of the
  // caller's boxing `bgroup()` (tcolorbox `\dispExample`, `\lx@lstenv@body`'s
  // caller). `\begin{lstlisting}` and `\lstinputlisting` instead EMIT
  // `\begingroup` as their first token and leave no frame behind at expansion
  // time (`lst_group_opener` + `lst_process_display_scoped`, whose closer is
  // `\endgroup`) — tex.web §785
  // `align_peek` expands a cell's first token BEFORE the row and cell frames
  // exist, so a frame pushed during expansion (the former `bgroup()`) sat
  // under the `p{}` cell's box frame and the box's own `}` closed the wrong
  // group ("`\endgroup` Attempt to close non-boxing group", "`\@@tabular`
  // Attempt to end mode"; pfdicons-doc:996, tikzcodeblocks-documentation:679,
  // shipunov; Perl identical, pdflatex clean). A `}` TOKEN here was also
  // wrong: §347 moves `align_state` only for catcode-1/2 characters. Guard:
  // `perfect_kernel_batch54::block_listing_in_a_paragraph_cell`.
  trailer.push(T_CS!("\\lx@hidden@egroup"));

  (body_tokens, trailer)
}

/// The display listing's group opener, emitted as TOKENS so the group is
/// opened at digestion, in stream order (listings.sty `\lst@Init` under the
/// environment's `\begingroup`): `\bgroup\lx@lst@activate{env}[<keys>]`.
/// The primitive re-activates the listing keys inside that group for the
/// digestion-time consumers (`\lstname`, styles, `LISTINGS_POSTAMBLE`).
/// Run a captured example body the way the real packages do — written to a
/// temp file and `\input` back (tcolorbox.sty:2811-2820 `\tcbwritetemp`/
/// `\tcbusetemp`, showexpl.sty:208 `\SX@put@code@result`): `\input`
/// re-tokenizes character by character, so a mid-body catcode change
/// (`\ExplSyntaxOn`, `\makeatletter`, `\verb`) applies to what follows.
/// Eagerly `Tokenize!`-ing the body froze the outer regime (csvsimple-l3:
/// `\tl_new:N` split at a subscript `_`). Returns the `\input{…}` tokens.
pub fn lst_run_body_via_input(env: &str, text: &str) -> Result<Tokens> {
  // The conversion's count (a State value): the name reaches the log ("Processing content lx-LTXexample-1.tmp"), and a
  // worker's next paper counted on from the last's (revST3b).
  let n = lookup_int("lx@lst@bodies") + 1;
  assign_value("lx@lst@bodies", Stored::Int(n), Some(Scope::Global));
  let name = format!("lx-{env}-{n}.tmp");
  ::latexml_core::binding::virtual_files::vfs_store(&name, text);
  // Built by hand: `Invocation!` consults `\input`'s parameter list, which
  // reads its own argument, and would drop the braced name.
  let mut inv = vec![T_CS!("\\input"), T_BEGIN!()];
  inv.extend(ExplodeText!(&name));
  inv.push(T_END!());
  Ok(Tokens::new(inv))
}

pub fn lst_group_opener(env: &str, kv: Option<&KeyVals>) -> Result<Vec<Token>> {
  let keys = match kv {
    Some(kv) => kv.revert()?.unlist(),
    None => Vec::new(),
  };
  Ok(lst_group_opener_keys(env, keys))
}

/// [`lst_group_opener`] for a caller holding its keys as the tokens of a key list (`key=value,…`), as minted's
/// `\begin{minted}` builds `language=<lang>,<opts>`.
pub fn lst_group_opener_keys(env: &str, keys: Vec<Token>) -> Vec<Token> {
  let mut out = vec![
    T_CS!("\\begingroup"),
    T_CS!("\\lx@lst@activate"),
    T_BEGIN!(),
  ];
  out.extend(ExplodeText!(env));
  out.push(T_END!());
  if !keys.is_empty() {
    out.push(T_OTHER!("["));
    out.extend(keys);
    out.push(T_OTHER!("]"));
  }
  out
}

/// [`lst_process_display`] for a caller whose group is the `\begingroup`
/// token `lst_group_opener` emitted: the trailer's closer is `\endgroup`.
pub fn lst_process_display_scoped(name: Option<Tokens>, text: &str) -> Vec<Token> {
  lst_scoped(lst_process_display(name, text))
}

/// [`lst_process_display_scoped`] for the body of a listings environment, read under `\lst@setcatcodes`.
fn lst_process_environment(name: Option<Tokens>, text: &str) -> Vec<Token> {
  assign_value(BODY_IS_ENVIRONMENT, Stored::Bool(true), None);
  let display = lst_process_display_scoped(name, text);
  assign_value(BODY_IS_ENVIRONMENT, Stored::Bool(false), None);
  display
}

/// Re-close a display produced by [`lst_process_display`] /
/// [`lst_process_display_with`] for a `\begingroup`-token caller: the boxing
/// closer `\lx@hidden@egroup` becomes `\endgroup`, and the display runs the
/// listing's `\lst@Init`/`\lst@DeInit` bracket (`lst_bracket`), as listings.sty's
/// displays do: `lstlisting` and `\lstnewenvironment` (:2218-2222, the end code after
/// `\lst@DeInit`), `\lst@InputListing` (:2119-2124), showexpl's code (`\lstinputlisting`, showexpl.sty:392).
pub fn lst_scoped(result: Vec<Token>) -> Vec<Token> { lst_reclose(result, true) }

/// The boxing closer `\lx@hidden@egroup` of a display becomes `\endgroup`, inside the
/// `\lst@Init`/`\lst@DeInit` bracket when `bracketed`.
fn lst_reclose(mut result: Vec<Token>, bracketed: bool) -> Vec<Token> {
  result.pop();
  if bracketed {
    lst_bracket(result, T_CS!("\\endgroup"))
  } else {
    result.push(T_CS!("\\endgroup"));
    result
  }
}

/// A listing diverted to a file (`\lst@BeginWriteFile`) still runs `\lst@Init\relax` and its `\lst@DeInit`.
fn lst_writefile_bracket() -> Vec<Token> {
  vec![T_CS!("\\lst@Init"), T_CS!("\\relax"), lst_deinit()]
}

/// A listing's `\lst@DeInit`: while a target listings' write-file commands opened is open, `\lst@WFBegin` has let
/// it to `\lst@WFDeInit` (lstmisc.sty:50-59), the copy taken when the aspect loaded (:67-68), so a hook added later
/// does not run.
fn lst_deinit() -> Token {
  let wf_deinit = T_CS!("\\lst@WFDeInit");
  if lst_writefile_armed()
    && lookup_bool("LST@WF@aspect")
    && lookup_definition(&wf_deinit).ok().flatten().is_some()
  {
    wf_deinit
  } else {
    T_CS!("\\lst@DeInit")
  }
}

/// A display listing runs its DisplayStyle hook (listings.sty:2117, :2220), an inline one its TextStyle hook (:1945),
/// before `\lst@Init`, so a style or a copied `\lst@Init` testing `\lst@ifdisplaystyle` takes the listing's branch
/// (2110.13238, 2302.12783, 2004.10655, 2604.14038: `basicstyle=…\lst@ifdisplaystyle\footnotesize\fi`).
fn lst_style_hook(display: bool) -> Token {
  if display {
    T_CS!("\\lsthk@DisplayStyle")
  } else {
    T_CS!("\\lsthk@TextStyle")
  }
}

/// listings.sty:1743-1830: a display listing runs `\lst@Init\relax` before its lines and `\lst@DeInit` after them, then
/// its group's `closer`, so a hook a document adds to either runs where TeX runs it (LISTINLINE, LSTDISPLAYINIT;
/// witness 2411.07667). The binding's own pair, a group, adds no markup. Its style hook (`lst_style_hook`) first.
fn lst_bracket(lines: Vec<Token>, closer: Token) -> Vec<Token> {
  let mut out = Vec::with_capacity(lines.len() + 5);
  out.extend([lst_style_hook(true), T_CS!("\\lst@Init"), T_CS!("\\relax")]);
  out.extend(lines);
  out.extend([lst_deinit(), closer]);
  out
}

/// Perl: lstProcessDisplay — generate full display listing with optional caption/title.
pub fn lst_process_display(name: Option<Tokens>, text: &str) -> Vec<Token> {
  let processed = lst_process("block", text).unlist();
  lst_process_display_with(name, text, processed)
}

/// A tcolorbox listing box's phantom code (`hypertarget`, `label`, `step`, `index`;
/// `tcb_resolve_listing_mode`) runs inside the box at its start, as tcolorbox runs it
/// (tcolorbox.sty:1154-1161): here at the start of the listing's first line, after its
/// `\@lst@startline{…}` — a `listing` holds only lines, and a line has the id a `\label` names
/// (before the listing it opened a paragraph of its own and labelled the element before). An empty
/// listing gets one empty, unnumbered line for it — tcolorbox still draws the box and runs the code
/// in it, and a `listing` holds nothing else — so its anchor, `step` and `label` still happen.
fn with_tcb_phantom(mut processed: Vec<Token>) -> Vec<Token> {
  let Some(Stored::Tokens(phantom)) = lookup_value("tcb_pending_phantom") else {
    return processed;
  };
  AssignValue!("tcb_pending_phantom" => Stored::None, Scope::Global);
  // (its `label` names the box's step, which the listing's start forgot: `\lx@lst@renote@raw@refstep`)
  // Nor does it name the line: the box runs it before the listing ([`line_labels`]).
  let number_line = T_CS!("\\lx@lst@number@line");
  let number_line_saved = T_CS!("\\lx@lst@number@line@saved");
  let relax = T_CS!("\\relax");
  let let_to = T_CS!("\\let");
  let phantom = Tokens::new(
    [
      T_CS!("\\lx@lst@renote@raw@refstep"),
      let_to,
      number_line_saved,
      number_line,
      let_to,
      number_line,
      relax,
    ]
    .into_iter()
    .chain(phantom.unlist())
    .chain([let_to, number_line, number_line_saved])
    .chain([
      let_to,
      T_CS!("\\@currentlabel"),
      T_CS!("\\lx@lst@line@number"),
    ])
    .collect(),
  );
  let Some(start) = processed
    .iter()
    .position(|t| *t == T_CS!("\\@lst@startline"))
  else {
    let mut line = vec![T_CS!("\\@lst@startline"), T_BEGIN!(), T_END!()];
    line.extend(phantom.unlist());
    line.push(T_CS!("\\@lst@endline"));
    processed.splice(0..0, line);
    return processed;
  };
  let mut depth = 0usize;
  for at in start + 1..processed.len() {
    match processed[at].get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => {
        depth = depth.saturating_sub(1);
        if depth == 0 {
          processed.splice(at + 1..at + 1, phantom.unlist());
          break;
        }
      },
      _ => {},
    }
  }
  processed
}

/// Like [`lst_process_display`], but the block body tokens are supplied by the
/// caller (see [`lst_process_block_with`]). The caption/title/label wrapping,
/// float numbering, and container are identical to the re-parsed path — only the
/// per-line content differs. Used by the minted frozencache color path.
pub fn lst_process_display_with(
  name: Option<Tokens>,
  text: &str,
  processed: Vec<Token>,
) -> Vec<Token> {
  // Perl listings.sty.ltxml:170-178 (`%lstFilenameRPL`): re-encode certain characters of the name
  // (typewriter-like, but not the typewriter font), `_` → `\textunderscore`, `$` → `\textdollar`.
  // Digested as they come, a file name's `_` other char was font-decoded through OT1, whose slot
  // 0x5F is the dot accent: `dataname="lstu˙x.txt"` (guard
  // `perfect_kernel_gemini::listings_name_keeps_its_underscore`).
  let name = name.map(|n| {
    Tokens::new(
      n.unlist()
        .into_iter()
        .map(|t| {
          if t.text == pin!("_") {
            T_CS!("\\textunderscore")
          } else if t.text == pin!("$") {
            T_CS!("\\textdollar")
          } else {
            t
          }
        })
        .collect(),
    )
  });
  let processed = with_tcb_phantom(processed);
  let (mut body, trailer) = lst_process_block_with(name.clone(), text, processed);

  // `nolol` (listings.sty:1409-1411; `\lstKV@SetIf` reads the value's first letter) keeps the listing
  // out of the list of listings: `\lst@MakeCaption` (:1644-1656) writes the `lol` entry — the caption,
  // or the bare name of a named listing — only without it. Perl ignores the key
  // (listings.sty.ltxml:889 `# Ignorable`), so every named listing is a `lol` float whose toc caption
  // is its name: tcolorbox's read-back of its box body, `\lstinputlisting[nolol]{\jobname.listing}`
  // (tcblistings.code.tex:39/:45), put a `<toccaption>` "<job>.listing" in every raw `{tcblisting}`
  // box (2512.18601, 2606.05464, 2606.27251, 2607.12625; KNOWN_PERL_ERRORS #988). Guard
  // `perfect_kernel_batch77m::raw_tcblisting_read_back_is_not_listed`.
  let nolol = lst_get_literal("nolol").trim().starts_with(['t', 'T']);
  // A gobbled `\lst@MakeCaption` (listings.sty:1635-1663) makes no caption, title or `lol` entry at
  // all: tcolorbox's `listing remove caption` (tcblistings.code.tex:31-33, on by default) around its
  // read-back of a raw box, or — for the binding's listing environments, which run no such group — the
  // box's resolved setting (`tcolorbox_sty::tcb_store_pending_title`). Its box title is then the only
  // one: 2409.11413's `\lstset{title=\lstname}` emptied every box's "Listing N: …" title.
  // Guard `perfect_kernel_batch77m::tcb_box_title_replaces_the_listings_title`. The binding's own empty
  // `\lst@MakeCaption` equals `\@gobble` too (equality ignores `\long`), so it is told apart by identity.
  let make_caption = lookup_meaning(&T_CS!("\\lst@MakeCaption"));
  let gobbled = matches!(
    (&make_caption, lookup_meaning(&T_CS!("\\@gobble"))),
    (Some(a), Some(b)) if *a == b
  ) && !matches!(
    (&make_caption, lookup_meaning(&T_CS!("\\lx@lst@MakeCaption"))),
    (Some(Stored::Expandable(a)), Some(Stored::Expandable(b))) if Rc::ptr_eq(a, &b)
  );
  let tcb_remove_caption = lookup_bool("tcb_pending_remove_caption");
  AssignValue!("tcb_pending_remove_caption" => false, Scope::Global);
  let no_caption = gobbled || tcb_remove_caption;
  let nolol = nolol || no_caption;
  // Perl: AssignValue('LST@toctitle', $name) — so it shows up in list of listings
  if let Some(ref n) = name
    && !n.is_empty()
    && !nolol
  {
    assign_value("LST@toctitle", Stored::from(n.clone()), None);
  }

  // Check for caption/title/toctitle — Perl lines 183-193
  let (caption_tokens, mut title_tokens) = if no_caption {
    (Tokens!(), Tokens!())
  } else {
    (lst_get_tokens("caption"), lst_get_tokens("title"))
  };
  // A tcolorbox listing box's title (`tcolorbox_sty::tcb_store_pending_title`), the listing's own when
  // it has none: the box prints it above the listing, in its title bar (tcolorbox.sty:162-163
  // `\tcbtitle`), whatever listings' `captionpos` says — the box gobbles `\lst@MakeCaption`, so
  // `captionpos` never reaches it (2409.11413 setup.tex:86 `\lstset{captionpos=b}`: its 13 box titles
  // went below the code; 2402.13846 headers/lqa/listing.tex:35; 2508.16690 and 2301.07825 set it for
  // plain listings only, which keep it). Guard
  // `perfect_kernel_batch77m::tcb_box_title_stays_above_under_captionpos_b`.
  let mut title_from_tcb = false;
  if let Some(Stored::Tokens(tcb_title)) = lookup_value("tcb_pending_title") {
    AssignValue!("tcb_pending_title" => Stored::None, Scope::Global);
    if title_tokens.is_empty() {
      title_tokens = tcb_title;
      title_from_tcb = true;
    }
  }
  let toctitle_tokens = if no_caption {
    Tokens!()
  } else {
    lst_get_tokens("toctitle")
  };
  let label_tokens = lst_get_tokens("label");

  let mut numbered = false;
  let mut has_caption = false;

  if !caption_tokens.is_empty() {
    numbered = true;
    has_caption = true;
    // Perl lines 184-188: Extract optional [short caption] from caption text
    let mut toks: Vec<Token> = caption_tokens.unlist();
    let mut short_caption = Tokens!();
    if toks.first().map(|t| t.text == pin!("[")).unwrap_or(false) {
      while !toks.is_empty() && toks[0].text != pin!("]") {
        short_caption.unlist_mut().push(toks.remove(0));
      }
      if !toks.is_empty() {
        toks.remove(0);
      } // consume ']'
    }
    let caption = invoke(T_CS!("\\lstlisting@makecaption"), vec![
      short_caption,
      Tokens::new(toks),
    ]);
    let captionpos = lst_get_literal("captionpos");
    if captionpos == "t" {
      let mut new_body = caption;
      new_body.extend(body);
      body = new_body;
    } else {
      body.extend(caption);
    }
  } else {
    // A title (or a bare toc title) goes where `captionpos` puts it, as the caption does (Perl
    // listings.sty.ltxml:199-203 places whichever of the three it made; listings.sty:1658
    // `\lst@IfSubstring #1\lst@captionpos` prints the title at the top by default).
    let made = if !title_tokens.is_empty() {
      Some(invoke(T_CS!("\\lstlisting@maketitle"), vec![title_tokens]))
    } else if !toctitle_tokens.is_empty() {
      // Perl line 192-193: toctitle without caption/title
      Some(invoke(T_CS!("\\lstlisting@maketoctitle"), vec![
        toctitle_tokens,
      ]))
    } else {
      None
    };
    if let Some(made) = made {
      has_caption = true;
      if title_from_tcb || lst_get_literal("captionpos") == "t" {
        let mut new_body = made;
        new_body.extend(body);
        body = new_body;
      } else {
        body.extend(made);
      }
    }
  }

  // listings.sty:1641 writes a literal `\label{\lst@label}`. Perl builds
  // `Invocation(\label, label)` (listings.sty.ltxml:196-198), which reverts
  // the label against `\label`'s CURRENT parameters: under cleveref `\label`
  // is `\lx@cleverref@label[]` (cleveref_sty.rs), so the label went into the
  // `[]`, was lost, and the real `\label` then read the caption's expansion
  // as its argument (ualberta, unbtex-example).
  // KNOWN_PERL_ERRORS #285. Guard:
  // `sweep125_roots::listings_label_under_cleveref`.
  if !label_tokens.is_empty() {
    let mut new_body = Vec::new();
    if numbered {
      // (`\lst@MakeCaption`'s `\refstepcounter{lstlisting}` comes before the `\label`, listings.sty:1639; 2411.00037)
      new_body.extend([T_CS!("\\def"), T_CS!("\\@currentcounter"), T_BEGIN!()]);
      new_body.extend(ExplodeText!("lstlisting"));
      new_body.push(T_END!());
    }
    new_body.extend(engine::latex_constructs::typed_label(
      T_CS!("\\label"),
      None,
      label_tokens,
    ));
    new_body.extend(body);
    body = new_body;
  }

  // The trailer (the `\lstnewenvironment` end code + the `}` balancing the
  // caller's bgroup) runs AFTER the `{…}` display wrapper below — at the
  // environment's group level, as listings' `\newenvironment` does — so a
  // mode-switching begin/end pair (`\mdframed`…`\endmdframed`, cnltx's
  // `sourcecode`, `\begin{minipage}`…) meets its own frame, not the wrapper's
  // `{` ("Attempt to end mode internal_vertical" ×900 in cnltx_en; Perl
  // listings.sty.ltxml:205-212 puts it inside).
  let mut result = Vec::new();
  if numbered || has_caption {
    result.push(T_CS!("\\par"));
  }
  result.push(T_BEGIN!());

  // \def\lstname{...}
  if let Some(ref n) = name
    && !n.is_empty()
  {
    result.push(T_CS!("\\def"));
    result.push(T_CS!("\\lstname"));
    result.push(T_BEGIN!());
    result.extend_from_slice(n.unlist_ref());
    result.push(T_END!());
  }

  let name_nonempty = name.as_ref().is_some_and(|n| !n.is_empty());

  if numbered && nolol {
    result.extend(invoke(T_CS!("\\lx@listings@unlisted"), vec![Tokens::new(
      body,
    )]));
  } else if numbered || (name_nonempty && !nolol) {
    result.extend(invoke(T_CS!("\\@listings"), vec![Tokens::new(body)]));
  } else if has_caption {
    result.extend(invoke(T_CS!("\\@@listings"), vec![Tokens::new(body)]));
  } else {
    result.extend(body);
  }

  result.push(T_END!());
  result.extend(trailer);
  result
}

//======================================================================
// Region 10: Main LoadDefinitions block
//======================================================================

#[rustfmt::skip]
LoadDefinitions!({
  // Real listings.sty L93-95 boolean plumbing — raw add-on styles
  // (lstfiracode, matlab-prettifier, showexpl, asciilist) call these
  // internals directly; without them their `\ifx…\lst@true…\fi` chains
  // desync and cascade `Extra \else` / `unexpected \fi` (rbt-mathnotes 96
  // errs). The `wisdom_latexml_reimpl_internal_name_mismatch` shape.
  DefMacro!("\\lst@true", None, r"\let\lst@if\iftrue");
  DefMacro!("\\lst@false", None, r"\let\lst@if\iffalse");
  Let!("\\lst@if", "\\iffalse");
  // listings.sty:28-41 `\lst@InputCatcodes`/`\lst@RestoreCatcodes` set and restore
  // the catcodes of listings' own file reader, which this binding replaces (dtk.cls
  // :551/:570 calls them around a UTF-8 workaround; class census 2026-09-24).
  def_macro_noop("\\lst@InputCatcodes")?;
  def_macro_noop("\\lst@RestoreCatcodes")?;
  // listings.sty:1742 `\let\lst@ifdisplaystyle\iffalse`; each listing sets it in its own group (`lst_style_hook`,
  // the DisplayStyle/TextStyle hooks of :1740-1741). A style may test it, e.g.
  // `basicstyle=\ttfamily\lst@ifdisplaystyle\scriptsize\else\fi` (arXiv 2605.12091: undefined, so every listing raised
  // its `\else` and `\fi`, `Fatal:TooManyErrors`; Perl's binding lacks it too).
  Let!("\\lst@ifdisplaystyle", "\\iffalse");
  // listings.sty:908 `\lst@CCPutMacro{<class>}{<char>}{<code>}…\@empty\z@\@empty`
  // (character-class conversion table) and the per-character hooks
  // `\lst@ProcessOther`/`\lst@ttfamily` an add-on `\lstnewenvironment`
  // invokes directly (lstfiracode) — no character-conversion model here.
  RawTeX!(r"\def\lst@CCPutMacro#1\@empty\z@\@empty{}
\def\lst@ProcessOther#1#2{}\def\lst@ttfamily#1#2{}");
  //======================================================================
  // Region 1: Preamble (Perl lines 1-33)
  //======================================================================
  RequireResource!("ltx-listings.css");
  RequirePackage!("textcomp");

  // Stubs for listings.sty internal CSes that language-pack .sty files
  // (lstlang0.sty .. lstlang3.sty) reference when they raw-load. Our
  // hand-port implements the public API but skips the listings.sty
  // body that defines these, so the lang packs' raw-load fires
  // "undefined" cascades.
  //
  // \lst@Key{name}{default}{body} — register a Listings option key. We
  // don't materialize key registration (lst_activate has its own keyval
  // parser); stub as no-op.
  //
  // \lst@NormedDef takes `\cs` (no braces) + `{val}` and `\def`s \cs
  // to a normalized form of val. Implementing this faithfully needs a
  // DefToken parameter type — we use a closure to consume both args
  // and emit a `\def`. Witness: lstlang3.sty raw-load (3 papers in
  // Stage-13 v3) → cascade unblocks past these CSes.
  def_macro_noop("\\lst@Key{}{}{}")?;
  DefMacro!("\\lst@NormedDef DefToken {}", sub[(cs, val)] {
    let mut out = vec![T_CS!("\\def"), cs];
    out.push(T_BEGIN!());
    out.extend(val.unlist());
    out.push(T_END!());
    Ok(Tokens::new(out))
  });

  // \lstKV@SetIf{val}\ifFlag — listings' boolean key setter (TL
  // listings.sty L390): `\let \ifFlag \iftrue` if val starts with `t`,
  // else `\let \ifFlag \iffalse`. Used by `\lst@Key{name}{default}[t]
  // {\lstKV@SetIf{#1}\ifFlag}`. Note: this does NOT require a prior
  // `\newif\ifFlag` — it `\let`s the bare CS directly.
  // Witness: 2405.18399 (matlab-prettifier).
  DefMacro!("\\lstKV@SetIf{} DefToken", sub[(val, cs)] {
    let val_s = val.to_string();
    let target = if val_s.trim_start().chars().next().map(|c| c.to_ascii_lowercase()) == Some('t') {
      T_CS!("\\iftrue")
    } else {
      T_CS!("\\iffalse")
    };
    Ok(Tokens!(T_CS!("\\let"), cs, target))
  });

  // \lst@InstallFamily{...} / @{...} — from lstmisc.sty (L543, L558),
  // registers a "family" of style keys. We don't materialize this
  // machinery; stub both forms as no-ops so packages extending
  // listings (e.g. matlab-prettifier) don't crash on undefined CS.
  def_macro_noop("\\lst@InstallFamily{}{}{}{}{}")?;
  def_macro_noop("\\lst@InstallFamily@{}{}{}{}{}{}{}{}")?;

  // listings aspect machinery — `\lst@RequireAspects{<aspect-list>}`
  // is listings's plug-in loader for optional behaviour like
  // `writefile` (loaded by `showexpl.sty` to capture rendered code
  // for re-display). Most aspects are typesetting concerns our listings
  // model renders natively, so requiring them does nothing; `writefile`
  // is the one whose commands exist only once it is required
  // (lstmisc.sty:30 `\lst@BeginAspect{writefile}`), so it defines them
  // (`require_listings_aspects`). Witness: arXiv:1604.00381 / 1706.09226
  // (`\usepackage{showexpl}` calls `\lst@RequireAspects{writefile}` at
  // load time → cascade of `Error:undefined:\lst@RequireAspects` +
  // `\lstKV@OptArg` + `\lst@EndWriteFile` + downstream
  // `\SX@put@code@result` from showexpl).
  DefPrimitive!("\\lst@RequireAspects{}", sub[(aspects)] {
    require_listings_aspects(&do_expand(aspects)?.to_string());
  });
  // `\lstKV@OptArg` is a keyval helper used by aspect modules. The
  // listings binding doesn't expose listings's key parser; this no-op
  // matches the same content-preserving philosophy as the aspects.
  // Signature from lstmisc.sty: `\lstKV@OptArg[default]{arg}{body}`.
  def_macro_noop("\\lstKV@OptArg[]{}{}")?;

  // Initialize state values
  assign_value("LISTINGS_POSTAMBLE", Stored::Tokens(Tokens!()), None);
  assign_value("LISTINGS_DATA_COUNTER", Stored::Int(0), None);

  //======================================================================
  // Region 2: Top-level commands (Perl lines 35-153)
  //======================================================================

  // \lstset — set various Listings keys, read under `\lst@setcatcodes` (listings.sty:402)
  let lstset_keys = lst_setcatcodes_params("RequiredKeyVals:LST", &T_CS!("\\lstset"))?;
  DefPrimitive!("\\lstset", sub[_args] {
    let Some(args) = lst_read_under_setcatcodes(T_CS!("\\lstset"), false, &lstset_keys)? else {
      return Ok(Vec::new());
    };
    let kv: Option<KeyVals> = args.into_iter().next().unwrap_or_default().into();
    lst_activate(kv.as_ref());
  });

  // \lstinline — inline listing. Robust, as listings.sty:1941 `\newcommand\lstinline[1][]` is
  // (`\@protected@testopt`): an `\edef`/`\xdef` under `\@unexpandable@protect` keeps it unexpanded —
  // ifthen's `\ifthenelse{\equal{\lstinline|N|}{}}` evaluates its test in one (ifthen.sty:101-110),
  // where expanding it opened the inline listing's group inside the `\xdef` and the `\endgroup`
  // after it met that group (witnesses 1406.5453, 1605.05104). Perl's is an expandable macro
  // (listings.sty.ltxml:54).
  // The group is `\bgroup`'s (listings.sty:1942): 1902.06950 makes that `\hbox\bgroup`, for one use, in a formula.
  DefMacro!("\\lstinline", "\\leavevmode\\bgroup\\lx@lstinline", protected => true);
  // The options are `\lstinline`'s own argument (listings.sty:1941 `\newcommand\lstinline[1][]`, `\long`): a list
  // cut off by the end of its file abandons that call, named `\lstinline` (pdflatex: its reader `\\lstinline`; §392).
  let inline_keys = lst_setcatcodes_params("OptionalKeyVals:LST", &T_CS!("\\lx@lstinline"))?;
  DefMacro!("\\lx@lstinline", sub[_args] {
    let read = || inline_keys.read_arguments(None).map(Some);
    let Some(args) = read_call_arguments_of(T_CS!("\\lstinline"), true, false, read)? else {
      return Ok(Tokens!(T_CS!("\\egroup")));
    };
    let kv: Option<KeyVals> = args.into_iter().next().unwrap_or_default().into();
    lst_preset();
    lst_activate(kv.as_ref());
    Ok(Tokens!(lst_style_hook(false), T_CS!("\\lstinline@")))
  });
  // listings.sty:1951; a document's own inline command calls it too, in a group it opened (1303.1716's `\jq`:
  // `\hbox\bgroup…\lsthk@PreSet\lstset{…}\lsthk@TextStyle…\lstinline@`).
  DefMacro!("\\lstinline@", sub[_args] {
    // Perl #2824: mark this as an inline listing (local to the bgroup) so the
    // frame/background preamble constructors skip the box frame/bg. Set BEFORE
    // reading the arg, matching Perl `listings.sty.ltxml:61`.
    assign_value("LISTINGS_INLINE", Stored::Bool(true), None);
    // listings.sty:1941-1953: `\lst@Init\relax` runs before the body is read and `\lst@DeInit\egroup` ends it
    // (:1959, :1966, :1989), so a hook a document adds to either runs where TeX runs it — realboxes'
    // `\Colorbox{…}\bgroup\appto\lst@DeInit{\egroup}` closes its collected box there (witness 2411.07667).
    Ok(Tokens::new(vec![
      T_CS!("\\lst@Init"),
      T_CS!("\\relax"),
      T_CS!("\\lx@lstinline@"),
    ]))
  });
  DefMacro!("\\lx@lstinline@", sub[_args] {
    // Read opening delimiter under NORMAL catcodes — so `{`/`}` keep
    // BEGIN/END catcodes and the standard "closing brace" pairing works
    // for `\lstinline{a_word}`-style invocations. Perl reads `$init`
    // *before* the cattable swap (`listings.sty.ltxml:61` then `:289`).
    // Past the spaces, as `\@ifnextchar\bgroup` (listings.sty:1947) reads it: `\begin{lstinline}` and a line end.
    let init = read_non_space()?;
    let until = init.as_ref().map(|t| {
      if t.get_catcode() == Catcode::BEGIN {
        T_END!()
      } else {
        // listings.sty:1951-1967: text still to be read ends at the delimiter's CHARACTER (`\lst@InlineM`, `\+k+`;
        // `\lstMakeShortInline\|` puts the name before it); text that is tokens already ends at the delimiter TOKEN
        // (`\lst@InlineJ`: `\newcommand{\vb}[1]{\lstinline\!#1\!}`, witness 2409.07642). Perl compares strings (:62, :308).
        let character = short_inline::character_of(t).filter(|_| pushback_is_empty() || short_inline::is_made(t));
        character.map_or(*t, |c| T_OTHER!(c))
      }
    });
    // Alignment-ledger transparency: the `{` delimiter's `}` is consumed by
    // the raw reader below, so `settle_verbatim_brace_ledger` retracts the
    // gullet's count of it after the read. Together with `\bgroup` and
    // `\egroup` (a raw `T_END` the gullet would count as −1)
    // the inline listing leaves the ledger untouched for EVERY delimiter.
    // Otherwise `\lstinline|…|` inside a `p{}` cell left the count at −1 and
    // the row's `\\` was never recognised (bibleref-parse.tex L172: 28-error
    // unclosed-tabular cascade; `\verb` already used the hidden pair). Perl
    // listings.sty.ltxml:55-68 shares the leak. Guards:
    // `perfect_kernel_batch54::lstinline_pipe_in_p_column`,
    // `perfect_kernel_batch61::lstinline_in_text_in_align_cell`.
    // Switch to verbatim catcodes BEFORE reading the body, so e.g.
    // `\lstinline![ %rcx { 0 } ] = ... ->!` reads its `%` as OTHER
    // rather than as a comment-trigger that drops the rest of the
    // line and greedily consumes subsequent input hunting for the
    // closing `!`. Mirrors Perl `listings.sty.ltxml:289` `local $STATE
    // = $EMPTY_CATTABLE;`. Driver: 2301.10618 Tracking-mode `\item
    // \lstinline![ %rcx … ]!` cascade.
    //
    // Apply catcode tweaks via a fresh `push_frame` (so they're popped
    // on `pop_frame` below) — `begin_semiverbatim` would also reassign
    // MODE/IN_MATH which is unwanted here (the `\lstinline` body lives
    // inside the surrounding paragraph mode and the post-frame `\(`
    // math switches must keep working).
    // Capture the normal catcodes of the verbatim-tweaked chars BEFORE going
    // verbatim, so a mathescape'd `$…$` can restore them mid-read (Perl
    // `$STATE = $SAVESTATE`): within the math escape, `{`/`}` must balance and
    // `\{`/`\}` must be CS tokens, not OTHER chars. Without this a `\}` inside
    // `\lstinline{…$\{x\}$…}` prematurely matches the `}` close delimiter.
    let verbatim_chars = ['%', '\\', '{', '}', '$', '&', '#', '^', '_', '~'];
    let saved_catcodes: Vec<(char, Catcode)> = verbatim_chars
      .iter()
      .map(|&c| (c, lookup_catcode(c).unwrap_or(Catcode::OTHER)))
      .collect();
    push_frame();
    for c in verbatim_chars {
      assign_catcode(c, Catcode::OTHER, Some(Scope::Local));
    }
    // listings.sty:1960: the line's end is active and ends the listing, with an error; a space in a text TeX has read, and
    // in minted's code anywhere (`\FVExtraReadVArg`, fvextra.sty:520-547).
    if !lst_get_boolean("lx@pygments") && !lst_body_is_collected() {
      assign_catcode('\r', Catcode::ACTIVE, Some(Scope::Local));
    }
    let (body, close_counted) = listings_read_raw_string(until.as_ref(), &saved_catcodes, true)?;
    pop_frame()?;
    settle_verbatim_brace_ledger(init.as_ref(), close_counted);
    let mut result = Vec::new();
    result.extend(lst_process_inline(&body));
    if let Some(Stored::Tokens(post)) = lookup_value("LISTINGS_POSTAMBLE") {
      result.extend(post.unlist());
    }
    if lookup_bool("IN_MATH") {
      // listings sets its output in boxes (`\lst@OutputBox`, `\hbox to…{…}`), so in a formula the code is
      // text: its spaces show, and the `$` of a `literate` or a `mathescape` opens a formula (1902.06950, 1304.5661;
      // KNOWN_PERL_ERRORS 1577).
      result.splice(0..0, [T_CS!("\\hbox"), T_BEGIN!()]);
      result.push(T_END!());
    }
    result.push(lst_deinit());
    result.push(T_CS!("\\egroup")); // of `\lstinline`'s `\bgroup`, both align-neutral (see above)
    Ok(Tokens::new(result))
  });

  short_inline::define()?;

  // `\begin{lstinline}` is LaTeX's `\begin` running this command (latex.ltx `\begin`: `\csname#1\endcsname`); listings.sty
  // has no such environment, and Perl's (listings.sty.ltxml:90-95) took raw lines (2601.12813; KNOWN_PERL_ERRORS #1748).

  // \lstlisting — block listing environment. listings.sty:2275 makes `lstlisting` a `\lstnewenvironment`, whose options
  // are read under `\lst@setcatcodes` (:2206). Perl defines `\begin{lstlisting}` alone (listings.sty.ltxml:115), so a
  // `\let\orig\lstlisting` copied nothing (1604.00500, 2101.06485, 2507.06039, 1702.00719; KNOWN_PERL_ERRORS #1748).
  {
    let keys = lst_setcatcodes_params("OptionalKeyVals:LST", &T_CS!("\\lstlisting"))?;
    let read = move |_args: Vec<ArgWrap>| {
      let outer = lst_enclosing_environment("lstlisting")?;
      let is_environment = outer.is_none();
      let cs = lst_environment_caller("lstlisting", outer.as_deref());
      let Some(args) = lst_read_environment_arguments(cs, None, false, &keys, &Parameters::default())? else {
        if is_environment {
          lst_unread_end("lstlisting");
        }
        return Ok(Tokens!());
      };
      let kv: Option<KeyVals> = args.into_iter().next().unwrap_or_default().into();
      // The keys are activated in a frame of the EXPANSION only (they steer
      // how the raw lines are processed), popped before the expansion
      // returns; the digested listing re-activates them inside its own
      // `\bgroup` (see `lst_process_display`'s trailer note).
      bgroup();
      assign_value("current_environment", Stored::String(pin("lstlisting")), None);
      def_macro(T_CS!("\\@currenvir"), None, mouth::tokenize_internal(TeXString::assembled("lstlisting".into())), None)?;
      // Activate key-value options (language, style, etc.)
      lst_preset();
      lst_activate(kv.as_ref());
      let RawLines { text, own_end } =
        read_raw_lines_scanned("lstlisting", outer.as_deref(), BeginLineScanner::Listings, true);
      let mut out = if is_environment { lst_own_end_code("lstlisting") } else { Vec::new() };
      if lst_writefile_tee(&text) {
        let name = lst_get_tokens("name");
        let name_opt = if name.is_empty() { None } else { Some(name) };
        let result = lst_process_environment(name_opt, &text);
        egroup()?;
        out.extend(lst_group_opener("lstlisting", kv.as_ref())?);
        out.extend(result);
      } else {
        egroup()?;
        out.extend(lst_writefile_bracket());
      }
      if is_environment && own_end {
        lst_unread_end("lstlisting");
      }
      Ok(Tokens::new(out))
    };
    lst_define_environment("lstlisting", ExpansionBody::Closure(Rc::new(read)), None)?;
  }

  // Digestion-time key activation for a display listing (see
  // `lst_group_opener`): runs inside the `\bgroup` the opener emitted.
  DefPrimitive!("\\lx@lst@activate {} OptionalKeyVals:LST", sub[args] {
    let env = args.first().cloned().unwrap_or_default().to_string();
    let kv: Option<KeyVals> = args.get(1).cloned().unwrap_or_default().into();
    assign_value("current_environment", Stored::String(pin(&env)), None);
    def_macro(T_CS!("\\@currenvir"), None, mouth::tokenize_internal(TeXString::assembled(env)), None)?;
    lst_preset();
    lst_activate(kv.as_ref());
    Ok(())
  });

  // \lstinputlisting — read listing from file. The name is EXPANDED like
  // real listings' `\lst@InputListing` → `\input` does (Perl's binding
  // :124 reads it Semiverbatim): tcblistingscore.code.tex:25 hands
  // `\tcbuselistinglisting` the unexpanded `\kvtcb@listingfile`
  // (= `\jobname.listing`). Guard:
  // `perfect_kernel_batch56::raw_tcblisting_environment_round_trips_its_listing_file`.
  // Both arguments are read under `\lst@setcatcodes` (listings.sty:2069) by a macro `\lstinputlisting` expands to, as in
  // :2068-2070, so that etoolbox's `\pretocmd{\lstinputlisting}`, which expands it once, reads no input (2611.31924).
  let input_args = lst_setcatcodes_params("OptionalKeyVals:LST Semiverbatim", &T_CS!("\\lstinputlisting"))?;
  DefMacro!("\\lstinputlisting", "\\lx@lstinputlisting");
  DefMacro!("\\lx@lstinputlisting", sub[_args] {
    let Some(args) = lst_read_under_setcatcodes(T_CS!("\\lstinputlisting"), true, &input_args)? else {
      return Ok(Tokens!());
    };
    let mut args = args.into_iter();
    let kv: Option<KeyVals> = args.next().unwrap_or_default().into();
    let file: Tokens = args.next().unwrap_or_default().into();
    let filename = Expand!(file).to_string();
    let read = listings_read_raw_file(&filename)?;
    let found = read.is_some();
    let text = read.unwrap_or_default();
    bgroup();
    lst_preset();
    lst_activate(kv.as_ref());
    let mut name = lst_get_tokens("name");
    if name.is_empty() {
      name = Tokens::new(ExplodeText!(&filename));
    }
    // A missing file is listings.sty:2076-2080's `\lst@MissingFileError`, never `\lst@InputListing`: no
    // `\lst@Init`/`\lst@DeInit` (the empty listing after the Error is Perl's).
    assign_value(line_numbers::SOURCE_IS_FILE, Stored::Bool(true), None);
    let result = lst_reclose(lst_process_display(Some(name), &text), found);
    egroup()?;
    let mut out = lst_group_opener("lstinputlisting", kv.as_ref())?;
    out.extend(result);
    Ok(Tokens::new(out))
  });

  // Counters
  // listings.sty:1604-1609 declares `lstlisting` `\AtBeginDocument`, in its hook's place (label `listings`, before a
  // document's own hooks): until then `\@ifundefined{c@lstlisting}` is true, so a preamble's tocloft
  // `\newlistentry{lstlisting}{lol}{0}` has no "previously defined" error to raise (tocloft.sty:820-833). Under a
  // `\globaldefs\@ne`, that error's display `\protect` stayed for good and `\end`, `\normalfont`, `\ref` printed as text:
  // 2405.15073. Perl's binding declares it at load (listings.sty.ltxml:133), KPE #1217.
  // Guard: `perfect_kernel_batchm3::the_lstlisting_counter_waits_for_begin_document`.
  // Within the chapter where the class has chapters, unless `numberbychapter=false` (listings.sty:1601-1613): "Listing
  // 1.1", its id `Ch1.LST1`. Perl numbers through the document (KNOWN_PERL_ERRORS #1542; 1808.03380).
  DefPrimitive!("\\lx@lst@declare@counter{}", sub[(within)] {
    let within = within.to_string();
    NewCounter!("lstlisting", within.trim(), idprefix => "LST");
    Ok(())
  });
  DefPrimitive!("\\lst@@numberbychapter Until:\\end", sub[(value)] {
    let truth = if value.to_string().trim_start().starts_with(['t', 'T']) { "\\iftrue" } else { "\\iffalse" };
    let_i(&T_CS!("\\lst@ifnumberbychapter"), &T_CS!(truth), None);
    Ok(())
  });
  Let!("\\lst@ifnumberbychapter", "\\iftrue");
  // (the counter asked for too: under OmniBus `\thechapter` alone is an autoload stub, `has_chapter_counter`)
  RawTeX!(r"\AtBeginDocument[listings]{\@ifundefined{thechapter}{\let\lst@ifnumberbychapter\iffalse}{}%
  \@ifundefined{c@chapter}{\let\lst@ifnumberbychapter\iffalse}{}%
  \lst@ifnumberbychapter
    \lx@lst@declare@counter{chapter}\gdef\thelstlisting{\ifnum\c@chapter>\z@\thechapter.\fi\@arabic\c@lstlisting}%
  \else
    \lx@lst@declare@counter{document}\gdef\thelstlisting{\@arabic\c@lstlisting}%
  \fi}");
  DefMacro!("\\ext@lstlisting", "lol");
  NewCounter!("lstnumber");
  DefMacro!("\\thelstnumber", "\\arabic{lstnumber}");
  // lstmisc.sty:1236-1239 (`labels` aspect): a listing line's hyperref anchor
  // name, set `\AtBeginDocument` — `\lst@neglisting` (listings.sty:1693, the
  // count of uncaptioned listings) or, for a captioned listing, `\theHlstlisting`,
  // then `.\thelstnumber`. The binding keeps captions natively and never sets
  // `\lst@@caption` (and must not define it: `\lst@@<key>` names the binding's
  // key handlers, so an `\@empty` one hijacked the `caption` key), so the
  // uncaptioned branch is the definition. SASnRdisplay.sty:265-275
  // `\SnRHrefNumber` expands it once to prefix a series name (SASnRdisplay:
  // `undefined:\theHlstnumber`; Perl listings.sty.ltxml lacks it too). Guard:
  // `binding_singletons_56::listings_the_h_lstnumber_is_defined`.
  DefMacro!("\\lst@neglisting", "\\z@");
  at_begin_document(TokenizeInternal!(r"\def\theHlstnumber{\lst@neglisting.\thelstnumber}"))?;

  // listings.sty:320 `\let\lst@UserCommand\gdef` — the definer listings'
  // own `\lst@…` user-command declarations and third-party patches use
  // (`\lst@UserCommand\lstrenewenvironment#1#2#{…}`, tagpdfdocu-patches.sty:65).
  // The binding reimplements listings, so without it the raw patch's
  // `#1#2#` PARAM tokens leaked into digestion (tagpdf manual: 7×
  // "should never reach Stomach" + 6 undefined). Perl listings.sty.ltxml
  // omits it too. `\lst@XConvert#1\@nil` (listings.sty:211, the char-case
  // conversion the patch runs first) exists only to consume its delimiter,
  // and `\lstnewenvironment@` (:2xx) is a GOBBLE, not the real definer:
  // letting that patch's redefinition succeed would rebind lstlisting to
  // latex-lab's unimplemented `blockenv` template (tagpdf manual). Guards:
  // `perfect_kernel_batch54::lst_usercommand_is_gdef`,
  // `perfect_kernel_batch54::singleton_internal_surface`.
  Let!("\\lst@UserCommand", "\\gdef");
  // listings.sty:2267 \lst@TestEOLChar tests whether #1 is an EOL character;
  // tagpdfdocu-patches.sty calls it when hooking \lstlisting.
  RawTeX!(r"\def\lst@XConvert#1\@nil{}\def\lst@TestEOLChar#1{}\long\def\lstnewenvironment@#1#2#3{}");
  // listings.sty:291 \let\lstloadaspects\lst@RequireAspects
  Let!("\\lstloadaspects", "\\lst@RequireAspects");

  // listings' internals that documents' literate replacements, styles and patches read (the binding
  // reimplements listings, so none ran before):
  // - listings.sty:24-26 `\lst@CheckVersion{<version>}{<code>}`, which runs `<code>` unless listings is
  //   that version (the shipped lstpatch.sty for 1.3 skips itself: `\lst@CheckVersion{1.3}{… \endinput}`;
  //   run 340: 81 first errors, witnesses 2103.02487, 1310.1056, 2008.00343), `\lst@version` (:26, TL 2025's 1.11a);
  // - :405-414, :458-459 `\lst@mode` (a count) and the modes `\lst@nomode`, `\lst@Pmode`, `\lst@GPmode`
  //   (chardefs 0, 1, 2), which a literate replacement tests to color only outside strings and comments
  //   (`\ifnum\lst@mode=\lst@Pmode\relax{\color{…}#1}\else#1\fi`; run 340: 42 first errors, witnesses
  //   2508.14132, 2508.16318, 1811.09592) — never `\lst@Pmode` here, so the replacement's text as written;
  // - :481 `\lst@token` (toks) and `\lst@length`, the current token, which keyword styles rewrite
  //   (`\uppercase\expandafter{\expandafter\lst@token\expandafter{\the\lst@token}}`; run 340: 17 first errors,
  //   witnesses 2004.05517, 2209.11103, 2109.02379) — empty: the binding styles the token itself;
  // - :993-997 `\lst@SaveOutputDef{<charcode>}\cs`, the output of a character in a listing, saved for a
  //   replacement to print (`\lst@SaveOutputDef{`_}\underscore@prolog`; run 340: 50 first errors, witnesses
  //   2508.15166, 2407.20413, 2411.16111): the character itself.
  RawTeX!(r"\def\lst@version{1.11a}
\def\lst@CheckVersion#1{\edef\reserved@a{#1}\ifx\lst@version\reserved@a\expandafter\@gobble\else\expandafter\@firstofone\fi}
\newcount\lst@mode \chardef\lst@nomode=0 \chardef\lst@Pmode=1 \chardef\lst@GPmode=2 \lst@mode=\lst@nomode
\newtoks\lst@token \newcount\lst@length
\def\lst@SaveOutputDef#1#2{\begingroup\lccode`\~=#1\relax\lowercase{\endgroup\edef#2{\string~}}}");
  // More of listings' internals that literate replacements, styles and add-on packages call (G3 binding gaps, run 340
  // inventory), each as the binding's model makes it — no mode stack, no output boxes, every token output by the
  // binding itself:
  // - :431-449 `\lst@InterruptModes`/`\lst@ReenterModes`, which leave and re-enter the current modes around an escape:
  //   no mode is ever entered here (`\lst@mode` stays `\lst@nomode`, above), so there is nothing to leave or re-enter;
  // - :770-772 `\lst@PrintToken` and :561-570 `\lst@CalcLostSpaceAndOutput`, which output the pending token or box:
  //   nothing is pending (`\lst@token` is empty, above);
  // - :793-794 `\lst@whitespacetrue`/`false` (a literate `{->}{{$\to$\lst@whitespacefalse}}1`, 2012.14984,
  //   2206.00658) and :1697-1698 `\lst@boxtrue`/`false` (2504.10323), their switches (`\lst@boxtrue` a no-op, below);
  // - :1599 `\lst@label` (`\@empty` outside a listing, as the PreSet hook leaves it: the binding keeps the `label`
  //   key itself; 2505.04744's fancyvrb `formatcom` tests it), :1735 `\lst@aboveskip` (the key's default
  //   `\medskipamount`; 2608.14263), lstmisc.sty:1755 `\lst@frametextsep` (3pt) and :532 `\lst@width` (a dimen, zero
  //   outside a listing; 1704.06338's dbk_verbatim.sty reads both);
  // - lstmisc.sty:1880-1907 `\lst@FVConvert<text>\@nil`, which appends a fancyvrb line to `\lst@arg` as listings
  //   input, and :1743/:1802 `\lst@Init`/`\lst@DeInit`, which open and close a listing's group: here the line is
  //   appended as it is and the listing is that group. mmacells.sty:619-636 builds its inline cells from them and the
  //   hooks below (`\lsthk@PreSet\lstset{…}\lsthk@TextStyle\lst@Init\relax…\lst@DeInit`, as `\lstinline`,
  //   :1944-1945; 1705.02863, 1712.09863, 1806.04503, 2012.00279, 2012.07851 — 9 errors per paper);
  // - what a document's copy of :1802-1830 `\lst@DeInit` calls (1704.06338's dbk_misc.sty:105-148, run by the
  //   binding's `\lstinline`): :773 `\lst@XPrintToken` and :723 `\lst@DoNewLines` (nothing pending), :1838
  //   `\lst@EOLUpdate`, :700 `\lst@newlines`, :1801 `\lst@ifshowlines`, :1832 `\lst@maxwidth`, :1736
  //   `\lst@belowskip`, :1394 `\lst@multicols` and :1720-1722 `\lst@float` (no key of the binding sets either;
  //   `\lst@float` is `\relax` at top level too, where listings leaves it undefined outside a listing), :1831
  //   `\lst@@checkend`, and :1635 `\lst@MakeCaption` (empty: the binding makes a display's caption itself), kept as
  //   `\lx@lst@MakeCaption` so `lst_process_display_with` tells it from a gobbling one;
  // - what a document's copy of :1743-1795 `\lst@Init` calls, run by every display listing: as listings sets them,
  //   :1696 `\lst@boxpos` (`c`), :1739 `\lst@EveryDisplay` and :1795 `\lst@InitFinalize` (empty), :1588-1591
  //   `\lst@abovecaption`/`\lst@belowcaption` (`\smallskipamount`), :1774 `\lst@ltxlabel` (empty), lstmisc.sty:1277
  //   `\lst@ifresetmargins` (false); as no-ops, since the binding reads and outputs the characters itself, :877
  //   `\lst@Let` (which would rebind an active character), :420 `\lst@EnterMode` (no mode stack, above), :965
  //   `\lst@SelectCharTable` and :1839 `\lst@MProcessListing`. `\lst@boxtrue` is a no-op, so the copy never opens
  //   :1753-1757's box: :1813-1815 sizes it by `\lst@maxwidth`, which the binding does not measure.
  RawTeX!(r"\def\lst@InterruptModes{}\def\lst@ReenterModes{}\def\lst@PrintToken{}\def\lst@CalcLostSpaceAndOutput{}
\def\lst@whitespacetrue{\global\let\lst@ifwhitespace\iftrue}\def\lst@whitespacefalse{\global\let\lst@ifwhitespace\iffalse}
\lst@whitespacetrue
\def\lst@boxtrue{}\def\lst@boxfalse{\let\lst@ifbox\iffalse}\lst@boxfalse
\let\lst@label\@empty \def\lst@aboveskip{\medskipamount}\def\lst@frametextsep{3pt}\newdimen\lst@width
\def\lst@FVConvert#1\@nil{\expandafter\def\expandafter\lst@arg\expandafter{\lst@arg#1}}\let\lst@arg\@empty
\def\lst@Init#1{\begingroup}\def\lst@DeInit{\endgroup}
\def\lst@XPrintToken{}\def\lst@DoNewLines{}\def\lst@EOLUpdate{\lsthk@EOL\lsthk@InitVarsEOL}\newcount\lst@newlines
\let\lst@ifshowlines\iffalse \newdimen\lst@maxwidth \def\lst@belowskip{\medskipamount}\let\lst@multicols\@empty
\let\lst@float\relax \let\lst@@checkend\@checkend \def\lst@MakeCaption#1{}\let\lx@lst@MakeCaption\lst@MakeCaption
\def\lst@boxpos{c}\let\lst@EveryDisplay\@empty\let\lst@InitFinalize\@empty
\def\lst@abovecaption{\smallskipamount}\def\lst@belowcaption{\smallskipamount}\let\lst@ltxlabel\@empty
\let\lst@ifresetmargins\iffalse \def\lst@Let#1#2{}\def\lst@EnterMode#1#2{}\let\lst@SelectCharTable\@empty
\let\lst@MProcessListing\@empty");

  // \lstnewenvironment — define new listing environments
  // Perl: DefPrimitive('\lstnewenvironment {}[Number][] DefPlain DefPlain', sub { ... })
  // Creates the commands \name and \endname, as listings.sty:2199-2207 does ([`lst_define_environment`]): \name runs
  // the start code (with arg substitution), then reads raw lines and processes the listing display, for LaTeX's
  // \begin{name} or by itself (codebox.sty:347 \codeviewaux / \endcodeviewaux within an outer environment).
  // The two codes are read as `{}` and packed here rather than as Perl's
  // `DefPlain`: listings.sty:2194-2198 reads them as macro ARGUMENTS
  // (`\lstnewenvironment@`), not as definition bodies, so a file that ends
  // inside one is not tex.web's "File ended while scanning definition" (whose
  // recovery `}` would let the end code read on into the enclosing file); it
  // keeps the stop at the file's end (scanner_status, batch W9).
  DefPrimitive!("\\lstnewenvironment {}[Number][] {} {}", sub[(name, n_arg, opt_arg, start_code, end_code)] {
    let start_code = start_code.pack_parameters()?;
    let end_code = end_code.pack_parameters()?;
    let env_name = name.to_string();
    let n = latex_arg_count(n_arg.value_of())?;
    // Build parameter spec matching Perl's convertLaTeXArgs($n, $opt).
    // `[N][default]` syntax: N total args; if [default] present, the FIRST
    // arg is OPTIONAL with that default value. The default IS allowed to
    // be empty (`\lstnewenvironment{mycode}[1][]{...}{...}` is the
    // typical "1-arg optional with empty default" form).
    // Was: `is_some_and(|t| !t.is_empty())` — empty-default form was
    // mis-classified as "no optional", producing a `{}` required-arg
    // env that errored on `\begin{mycode}[caption=...]`. Driver: 2301.10618
    // acmart paper using `\lstnewenvironment{mycode}[1][]{...}` then
    // `\begin{mycode}[caption=...,label=...]`.
    // (the optional argument counts as one)
    let mandatory = "{}".repeat(n.saturating_sub(usize::from(opt_arg.is_some())));
    // A tcolorbox box reads its options as xparse does, past the line's end.
    let past_line = start_code.unlist_ref().contains(&T_CS!("\\lxtcblistingmode"));
    let cs = T_CS!(s!("\\begin{{{env_name}}}"));
    // The environment's arguments are read under `\lst@setcatcodes` (listings.sty:2206).
    let (options, mandatory) = (lst_setcatcodes_params("[]", &cs)?, lst_setcatcodes_params(&mandatory, &cs)?);
    // Move start_code / end_code / env_name directly into the closure
    // capture — none are used outside, so three setup-time clones are
    // avoided per `\lstnewenvironment` definition.
    // The begin macro returns TOKENS that run in the main stream — `{`,
    // `\lx@setcurrenvir`, the substituted start code, then
    // `\lx@lstenv@body{name}{outer}{end code}` — instead of digesting the start
    // code in an isolated mouth (Perl listings.sty.ltxml `Digest($start…)`).
    // A mode-switching start code (`\mdframed`, `\begin{minipage}`, cnltx's
    // `sourcecode` frame) is a constructor whose body must extend over the
    // listing that follows; digested in isolation it closed empty (the
    // frame element vanished) and its end code then met the display
    // wrapper's `{` ("Attempt to end mode internal_vertical" ×900 in
    // cnltx_en, chemnum, pixelart, modiagram, tasks). `\lx@lstenv@body`
    // captures the raw lines only after the start code has run, so
    // `\lstset` keys in it still govern the display, and it pushes the
    // postamble locally inside the `{` group.
    // `\name` run by another environment (tcolorbox's `\DeclareTCBListing` inside a `\NewDocumentEnvironment` wrapper,
    // codebox.sty:347) ends at the enclosing environment's `\end{outer}`; run by `\begin{name}` it ends only at
    // `\end{name}`, and a literal `\end{document}` in the listing is code ([`lst_enclosing_environment`]). Guard:
    // `perfect_kernel_batch56::lstnewenvironment_begin_form_keeps_literal_end_document`.
    let default = opt_arg;
    let defined = env_name.clone();
    let read = move |_args: Vec<ArgWrap>| {
        let begin_line = get_input_locator().from_line;
        let outer_env = lst_enclosing_environment(&env_name)?;
        let is_environment = outer_env.is_none();
        let cs = lst_environment_caller(&env_name, outer_env.as_deref());
        let args = if let Some(default) = &default {
          lst_read_environment_arguments(cs, Some(default), past_line, &options, &mandatory)?
        } else {
          lst_read_under_setcatcodes(cs, false, &mandatory)?
        };
        let Some(args) = args else {
          if is_environment {
            lst_unread_end(&env_name);
          }
          return Ok(Tokens!());
        };
        let sub_args: Vec<Option<Cow<Tokens>>> = args.iter()
          .map(|a| match a {
            ArgWrap::None => None,
            ArgWrap::Tokens(t) => Some(Cow::Borrowed(t)),
            ArgWrap::Token(t) => Some(Cow::Owned(Tokens::new(vec![*t]))),
            other => Some(Cow::Owned(Tokens::new(ExplodeText!(other.to_string())))),
          })
          .collect();
        // The environment's group is the `\begingroup` TOKEN (as
        // `\begin{lstlisting}`, `lst_group_opener`) and `\lx@lstenv@body`
        // closes it with `\endgroup`. A `{` here with 54x's
        // `\lx@hidden@egroup` closer left align_state +1 per listing, so in a
        // tabular the `&` after a listings cell was never a column end
        // (lexref: ltxdockit's `ltxcode` cells, sweep-37 regression). Guard:
        // `perfect_kernel_batch54::listings_environment_cell_ends_at_the_tab`.
        let mut out = if is_environment { lst_own_end_code(&env_name) } else { Vec::new() };
        out.push(T_CS!("\\begingroup"));
        out.extend(Invocation!(T_CS!("\\lx@setcurrenvir"), vec![Tokens::new(ExplodeText!(&env_name))]).unlist());
        out.push(T_CS!("\\lsthk@PreSet"));
        if !start_code.is_empty() {
          out.extend(start_code.substitute_parameters(&sub_args).unlist());
        }
        let end_subst = if end_code.is_empty() {
          Tokens::new(Vec::new())
        } else {
          end_code.substitute_parameters(&sub_args)
        };
        let outer_str = outer_env.unwrap_or_default();
        let copied =
          if past_line { Tokens::new(ExplodeText!(&begin_line.to_string())) } else { Tokens!() };
        out.extend(Invocation!(T_CS!("\\lx@lstenv@body"),
          vec![
            copied,
            Tokens::new(ExplodeText!(&env_name)),
            Tokens::new(ExplodeText!(&outer_str)),
            end_subst
          ]).unlist());
        Ok(Tokens::new(out))
    };
    // (tcolorbox's is a `\newenvironment`, tcblistingscore.code.tex:301-355)
    let scope = (!past_line).then_some(Scope::Global);
    lst_define_environment(&defined, ExpansionBody::Closure(Rc::new(read)), scope)?;
  });

  // Second half of `\lstnewenvironment`'s begin: runs after the start code,
  // inside the `{` group the begin macro opened. Reads the raw listing body,
  // records the end code as the postamble (locally — undone at the `}`),
  // and emits the display followed by that postamble and the closing `}`.
  // `copied`: the number of a tcolorbox listing box's `\begin` line ([`BeginLineScanner::Verbatim`]). `outer`: [`lst_enclosing_environment`].
  DefMacro!("\\lx@lstenv@body{}{}{}{}", sub[(copied, name, outer, end_code)] {
    let env_name = name.to_string();
    let outer_str = outer.to_string();
    let outer_opt = if outer_str.is_empty() { None } else { Some(outer_str.as_str()) };
    let post: Vec<Token> = if end_code.is_empty() { Vec::new() } else { end_code.unlist() };
    // The END code is emitted as plain trailing tokens (below), NOT armed as
    // the shared `LISTINGS_POSTAMBLE`: every listing display re-reads that
    // slot as its trailer, so an end code that itself displays a listing
    // (exsheets-listings.sty:89-112 `lstquestion` = `\lst@EndWriteFile
    // \begin{question}…\lstinputlisting{\jobname-exN.lst}…`) re-emitted the end
    // code from inside the nested display, opening a new question per turn
    // until `Fatal:Stomach:Recursion` (exsheets_en, sweep 39; pdflatex clean,
    // Perl escapes only because it never writes the round-trip file).
    // Guard: `perfect_kernel_batch56::lstnewenvironment_end_code_with_a_listing_does_not_recurse`.
    let scanner = if copied.is_empty() {
      BeginLineScanner::Listings
    } else {
      BeginLineScanner::Verbatim { begin_line: copied.to_string().parse().ok() }
    };
    let RawLines { text, own_end } =
      read_raw_lines_scanned(&env_name, outer_opt, scanner, copied.is_empty());
    let gives_back_end = outer_opt.is_none() && own_end;
    // The flag is the environment's own: `\lxtcblistingmode` sets it in a tcolorbox box's start code,
    // and it is taken here — before a diverted body returns below — so a later plain
    // `\lstnewenvironment` (no tcolorbox mode) does not execute its body as well
    // (`\newtcblisting{demo}{}` then `\lstnewenvironment{plain}{}{}`: the plain body was typeset a
    // second time as text). Guards
    // `perfect_kernel_batch77m::{plain_lstnewenvironment_after_a_tcb_box_does_not_run_its_body,
    // plain_lstnewenvironment_after_a_diverted_tcb_box_does_not_run_its_body}`.
    let execute = lookup_bool("LISTINGS_EXECUTE_BODY");
    AssignValue!("LISTINGS_EXECUTE_BODY" => false, Scope::Global);
    if !lst_writefile_tee(&text) {
      // A body diverted to a file (`\lst@BeginWriteFile`, lstmisc.sty:30-70)
      // is not displayed, but the environment still owes its END code: the
      // showexpl/pst-exa idiom opens `\setbox\@tempboxa=\hbox\bgroup` in the
      // start code and closes it with `\lst@EndWriteFile\egroup
      // \SX@put@code@result` in the end code (pst-exa.sty:163-170). Dropping
      // it left the `\hbox` open and lost the read-back result (pst-exa-doc).
      // Guard: `perfect_kernel_batch56::lstnewenvironment_writefile_runs_the_end_code`.
      // A tcolorbox box still runs its text part (`listing and text`): only the listing is diverted
      // (pdflatex prints the box's text, no code).
      let mut out = lst_writefile_bracket();
      if execute {
        out.extend(lst_run_body_via_input(&env_name, &text)?.unlist());
      }
      out.extend(post);
      out.push(T_CS!("\\endgroup"));
      if gives_back_end {
        lst_unread_end(&env_name);
      }
      return Ok(Tokens::new(out));
    }
    let lname = lst_get_tokens("name");
    let name_opt = if lname.is_empty() { None } else { Some(lname) };
    // (tcolorbox reads its box's listing back from a file)
    let mut out = if copied.is_empty() {
      lst_process_environment(name_opt, &text)
    } else {
      lst_process_display_scoped(name_opt, &text)
    };
    if !post.is_empty() {
      let closer = out.pop();
      out.extend(post);
      out.extend(closer);
    }
    // tcolorbox listings default to `listing and text` (tcblistingscore
    // .code.tex:429 → :205 `\tcbuselistingtext` = `\input{\kvtcb@listingfile}`,
    // :25): the body is displayed AND executed. `\lxtcblistingmode` sets the
    // flag from the resolved options; the execution runs after the display
    // and its postamble, inside the environment's group (postit's PostItNote
    // pictures never ran, so their `remember picture` coordinates were
    // "No shape named"). Guard:
    // `perfect_kernel_batch56::tcblisting_listing_and_text_executes_the_body`.
    // The execution runs inside the environment's group, like the real
    // `\tcbuselistingtext` inside its box: local definitions stay local,
    // `\global` ones (pgf's `remember picture` node registrations, postit)
    // escape as in TeX.
    // (the execute flag, taken above)
    if execute {
      let closer = out.pop();
      // tcolorbox's resolved `before lower*`/`after lower*` wrapper around the
      // executed part (`tikz lower`, tcolorbox.sty:712); empty for every other
      // box, absent without tcolorbox.
      let wrapped = lookup_meaning(&T_CS!("\\lx@tcb@execbefore")).is_some();
      if wrapped {
        out.push(T_CS!("\\lx@tcb@execbefore"));
      }
      out.extend(lst_run_body_via_input(&env_name, &text)?.unlist());
      if wrapped {
        out.push(T_CS!("\\lx@tcb@execafter"));
      }
      out.extend(closer);
    }
    if gives_back_end {
      lst_unread_end(&env_name);
    }
    Ok(Tokens::new(out))
  });

  //======================================================================
  // Region 3: Display processing constructors (Perl lines 155-271)
  //======================================================================

  // Caption macros. The list entry is the `[short]`, or the caption without one, chosen as the kernel's
  // `\@caption@@@` does (a `[short]` opening with a conditional, KNOWN_PERL_ERRORS #468).
  // listings.sty:1675 `\def\lst@makecaption{\def\@captype{lstlisting}\@makecaption}`: the caption is the class's
  // `\@makecaption`'s (`\lx@makecaption`, latex_constructs_rust_only.rs: "Listing 1: text", amsart's and IEEEtran's
  // "Listing 1. text"), and caption's when caption is loaded, which formats listings' captions as a float's
  // (`\lx@format@caption@@`, caption_sty.rs; caption.sty supports listings), where Perl's binding keeps
  // "Listing 1: text" for every class (listings.sty.ltxml:221-227). Guards
  // `perfect_kernel_batch78y::{ieeetran_listings_caption_takes_the_figure_format, caption_settings_reach_a_listing}`.
  // It starts at `\normalsize`, whatever the size around the listing (listings.sty:1663).
  DefMacro!("\\lstlisting@makecaption[]{}",
    "\\def\\@captype{lstlisting}\
     \\@@add@caption@counters\\begingroup\\normalsize\
     \\@@toccaption{\\lx@format@toctitle@@{lstlisting}{\\lx@toc@copy@text{#1}{#2}}}\
     \\lx@@caption{\\lx@format@caption@@{lstlisting}{#2}}\\endgroup");
  DefMacro!("\\fnum@lstlisting", "\\lstlistingname\\nobreakspace\\thelstlisting");
  DefMacro!("\\format@title@lstlisting{}", "\\lx@makecaption{lstlisting}{#1}");
  // The toc copy is digested with notes and `\label` neutralized (DIVERGENCES #399; 2605.15775).
  DefMacro!("\\lstlisting@maketitle{}", "\\@@toccaption{{\\lx@toc@copy@neutralize\\lx@reread@copy#1}}\\lx@@caption{#1}");
  DefMacro!("\\lstlisting@maketoctitle{}", "\\@@toccaption{{\\lx@toc@copy@neutralize#1}}");
  DefMacro!("\\lstlistingname", "Listing");
  DefMacro!("\\lstlistlistingname", "Listings");
  def_macro_noop("\\thename")?;
  DefMacro!("\\lstnumbertyperefname", "\\lx@latin@name{line}");
  def_macro_noop("\\lst@HRefStepCounter{}")?;
  // \lstname — placeholder for the current listing's filename (set inside
  // lstlisting/lstinputlisting bodies via the runtime \def\lstname{...}
  // around L1708-L1717). Pre-define as empty at top level so users can
  // reference it inside \lstset{title=\lstname,...} or other lazy-expansion
  // contexts before any listing has been opened. Driver: 1903.02915 R=1 → R=0.
  def_macro_noop("\\lstname")?;

  // Inline listing constructor. A listing's characters are boxed column by column (listings' default
  // `columns=fixed`), so no TeX ligature forms in its code: `cout << x`, `a -- b` print as typed (pdflatex), where the
  // roman default `basicstyle` would otherwise ligate them to « and – (`_noligatures`, document.rs
  // `apply_text_ligatures`; on the listing lines below too). `columns=flexible` would ligate; not modelled. Guard
  // `perfect_kernel_batch60::listing_code_is_not_ligatured`.
  DefConstructor!("\\@listings@inline {}",
    "<ltx:text class='ltx_lstlisting' _noautoclose='1' _noligatures='1'>#1</ltx:text>",
    enter_horizontal => true,
    reversion => "\\lstinline{#1}");

  // Numbered float form. `^^` float-up as the kernel floats (KPE #190): a
  // `\lstinputlisting` (always a `lol` float, Perl listings.sty.ltxml:131)
  // inside `quote` escapes to the nearest float-bearing container (bashful:
  // minipage > quote > listing).
  DefConstructor!("\\@listings {}",
    "^^<ltx:float inlist='lol' xml:id='#id' class='ltx_lstlisting'>\
     #tags\
     #1\
     </ltx:float>",
    mode => "internal_vertical",
    before_digest => {
      engine::latex_constructs::before_untyped_float("lstlisting")?;
    },
    after_digest => sub[whatsit] {
      engine::latex_constructs::after_float(whatsit);
    });
  // The numbered form of a `nolol` listing: numbered, in no list (`lst_process_display_with`
  // chooses it while the listing's keys are in force; KNOWN_PERL_ERRORS #988).
  DefConstructor!("\\lx@listings@unlisted {}",
    "^^<ltx:float xml:id='#id' class='ltx_lstlisting'>\
     #tags\
     #1\
     </ltx:float>",
    mode => "internal_vertical",
    before_digest => {
      engine::latex_constructs::before_untyped_float("lstlisting")?;
    },
    after_digest => sub[whatsit] {
      engine::latex_constructs::after_float(whatsit);
    });

  // Unnumbered float form (with caption)
  DefConstructor!("\\@@listings {}",
    "^^<ltx:float xml:id='#id' class='ltx_lstlisting'>\
     #tags\
     #1\
     </ltx:float>",
    mode => "internal_vertical",
    properties => {
      RefStepID!("lstlisting")?
    },
    before_digest => {
      engine::latex_constructs::before_untyped_float("lstlisting")?;
    },
    after_digest => sub[whatsit] {
      engine::latex_constructs::after_float(whatsit);
    });

  // Block listing constructor — holds the actual content + base64 data.
  //
  // Audit breadcrumb: Perl listings.sty.ltxml L262 attaches an
  // `afterDigest` hook that sets whatsit properties by looking up
  // `LISTINGS_DATA_<counter>`. Rust shifts that work into a `properties`
  // closure (runs at construction time instead of digestion time).
  // Both populate the #lstdata / #lstmime / #lstenc template slots —
  // observable XML identical. Intentional afterDigest → properties
  // kind-translation so the count-diff audit (Perl 3 vs Rust 2
  // `after_digest`) is a documented false positive.
  // A listing starts: listings makes `\@currentlabel` its line number's (lstmisc.sty:1228 `\lst@Init`, and
  // `\refstepcounter{lstnumber}` per line, :1225), so a `\label` in it names no raw step made before it
  // (`forget_raw_refstep`; a `\refstepcounter{problem}` then an unnumbered `lstlisting` with `(*\label{ln1}*)`
  // named the problem, 41; pdflatex the line's 2: [`line_labels`]). A tcolorbox listing box notes its own step again where its phantom code runs
  // (`with_tcb_phantom`, `\lx@lst@renote@raw@refstep`; 2609.20563).
  DefConstructor!("\\@@listings@block {} {} {}",
    "<ltx:listing class='#lstclass' data='#lstdata' datamimetype='#lstmime' \
     dataencoding='#lstenc' dataname='#3' cssstyle='#cssstyle' framed='#framed' \
     framecolor='#framecolor'>#2</ltx:listing>",
    mode => "internal_vertical",
    before_digest => {
      forget_raw_refstep();
    },
    properties => sub[args] {
      // Try multiple indices to find the counter
      let c = args.iter()
        .find_map(|a| {
          a.as_ref().and_then(|d| {
            let s = d.to_string();
            if s.parse::<i64>().is_ok() && !s.is_empty() { Some(s) } else { None }
          })
        })
        .unwrap_or_default();
      let data_key = s!("LISTINGS_DATA_{c}");
      let text = lookup_value(&data_key)
        .map(|v| v.to_string())
        .unwrap_or_default();
      let encoded = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
      let mut props = stored_map!("lstdata" => Stored::String(pin(&encoded)),
        "lstmime" => Stored::String(pin("text/plain")),
        "lstenc" => Stored::String(pin("base64")));
      // The listing's own settings, for its size ([`lst_block_size`]), read while they are in force.
      props.insert("lst_aboveskip", Stored::Dimension(lst_skip("aboveskip")?));
      props.insert("lst_belowskip", Stored::Dimension(lst_skip("belowskip")?));
      let breaklines = lst_get_boolean("breaklines");
      props.insert("lst_breaklines", Stored::Bool(breaklines));
      // A line longer than `\linewidth` breaks (lstmisc.sty:1308-1326), so the HTML wraps it (`ltx_lst_breaklines`;
      // 2203.13474, ar5iv issue 130). Perl's listing never breaks.
      let class = if breaklines { "ltx_lstlisting ltx_lst_breaklines" } else { "ltx_lstlisting" };
      props.insert("lstclass", Stored::String(pin(class)));
      if let Some(frame) = lst_frame_sides(&lst_get_literal("frame")) {
        let margin = Some(lst_get_literal("framesep"));
        let mut frame = framed_properties(FramedOptions { frame: Some(frame), margin, ..FramedOptions::default() });
        if !colours::frame_has_rules()? {
          frame.remove("framed");
          frame.remove("framecolor");
        }
        props.0.extend(frame.0);
      }
      Ok(props)
    },
    sizer => sub[whatsit] { lst_block_size(whatsit) });

  // The box's step, which the listing's start forgot (`forget_raw_refstep`), named by the label of a tcolorbox listing
  // box's phantom code (`with_tcb_phantom`): tcolorbox runs that code in the box before the listing
  // (tcolorbox.sty:1154-1161, :1925).
  DefPrimitive!("\\lx@lst@renote@raw@refstep", {
    renote_forgotten_raw_refstep()?;
  });

  line_labels::define()?;

  // List of listings
  DefConstructor!("\\lstlistoflistings",
    "<ltx:TOC lists='lol' scope='global'><ltx:title>#name</ltx:title></ltx:TOC>",
    properties => {
      let name_toks = digest_in_group_if(T_CS!("\\lstlistlistingname"))?;
      stored_map!("name" => name_toks)
    });

  //======================================================================
  // Region 7: KeyVal definitions (Perl lines 652-1098)
  //======================================================================

  // 4.3 Space and placement
  DefKeyVal!("LST", "float", "");
  DefKeyVal!("LST", "floatplacement", "");
  // listings stores every length key as a MACRO, not a dimen
  // (lstmisc.sty:1193 `\lst@Key{numbersep}{10pt}{\def\lst@numbersep{#1}}`,
  // likewise aboveskip/belowskip/lineskip/linewidth/x*margin/break*/frame*/
  // rulesep), so `numbersep=\dimexpr-5pt+\addnumbersep\relax` may name a
  // macro defined only LATER (abntexto-uece.tex:402/406). Perl's
  // `DefKeyVal('LST','numbersep','Dimension')` (listings.sty.ltxml:875) evaluates
  // at \lstset time — SHARED failure; pdflatex is clean. Nothing reads these
  // keys as dimensions, so store the tokens as listings does.
  // Guard: `perfect_kernel_batch56::listings_length_keys_are_lazy`.
  DefKeyVal!("LST", "aboveskip", "");
  DefKeyVal!("LST", "belowskip", "");
  DefKeyVal!("LST", "lineskip", "");
  DefKeyVal!("LST", "boxpos", "");

  // 4.4 Printed range
  DefKeyVal!("LST", "print", "", "true");
  DefKeyVal!("LST", "firstline", "Number");
  DefKeyVal!("LST", "lastline", "Number");
  DefKeyVal!("LST", "showlines", "", "true");
  DefKeyVal!("LST", "emptylines", "");
  DefKeyVal!("LST", "gobble", "");

  // 4.5 Language and styles
  DefKeyVal!("LST", "style", "");
  DefKeyVal!("LST", "language", "");
  DefKeyVal!("LST", "alsolanguage", "");
  DefKeyVal!("LST", "defaultdialect", "");
  DefKeyVal!("LST", "printpod", "", "true");
  DefKeyVal!("LST", "usekeywordsintag", "", "true");
  DefKeyVal!("LST", "tagstyle", "");
  DefKeyVal!("LST", "markfirstintag", "");
  DefKeyVal!("LST", "makemacrouse", "", "true");

  // 4.6 Appearance
  DefKeyVal!("LST", "basicstyle", "");
  DefKeyVal!("LST", "identifierstyle", "");
  DefKeyVal!("LST", "commentstyle", "");
  DefKeyVal!("LST", "stringstyle", "");
  DefKeyVal!("LST", "keywordstyle", "");
  DefKeyVal!("LST", "ndkeywordstyle", "");
  DefKeyVal!("LST", "classoffset", "Number");
  DefKeyVal!("LST", "texcsstyle", "");
  DefKeyVal!("LST", "directivestyle", "");
  DefKeyVal!("LST", "emph", "");
  DefKeyVal!("LST", "moreemph", "");
  DefKeyVal!("LST", "deleteemph", "");
  DefKeyVal!("LST", "emphstyle", "");
  DefKeyVal!("LST", "delim", "");
  DefKeyVal!("LST", "moredelim", "");
  DefKeyVal!("LST", "deletedelim", "");

  // 4.7 Getting characters right
  DefKeyVal!("LST", "extendedchars", "", "true");
  DefKeyVal!("LST", "inputencoding", "");
  DefKeyVal!("LST", "upquote", "", "true");
  DefKeyVal!("LST", "tabsize", "Number");
  DefKeyVal!("LST", "showtabs", "", "true");
  DefKeyVal!("LST", "tab", "");
  DefKeyVal!("LST", "showspaces", "", "true");
  DefKeyVal!("LST", "showstringspaces", "", "true");
  DefKeyVal!("LST", "formfeed", "");

  // 4.8 Line numbers
  DefKeyVal!("LST", "numbers", "");
  DefKeyVal!("LST", "stepnumber", "Number");
  DefKeyVal!("LST", "numberfirstline", "", "true");
  DefKeyVal!("LST", "numberstyle", "");
  DefKeyVal!("LST", "numbersep", "");
  DefKeyVal!("LST", "numberblanklines", "", "true");
  DefKeyVal!("LST", "firstnumber", "");
  DefKeyVal!("LST", "name", "Semiverbatim");

  // 4.9 Captions
  DefKeyVal!("LST", "title", "");
  DefKeyVal!("LST", "caption", "");
  DefKeyVal!("LST", "label", "Semiverbatim");
  DefKeyVal!("LST", "nolol", "", "true");
  DefKeyVal!("LST", "captionpos", "");
  DefKeyVal!("LST", "numberbychapter", "", "true");
  DefKeyVal!("LST", "abovecaptionskip", "");
  DefKeyVal!("LST", "belowcaptionskip", "");

  // 4.10 Margins and line shape
  DefKeyVal!("LST", "linewidth", "");
  DefKeyVal!("LST", "xleftmargin", "");
  DefKeyVal!("LST", "xrightmargin", "");
  // Real \lst@Key{xleftmargin} stores the value as \lst@xleftmargin; raw
  // styles read it directly (bohr/cntformats family, 8 bundles). Default 0pt.
  RawTeX!(r"\def\lst@xleftmargin{0pt}\def\lst@xrightmargin{0pt}");
  // Internal line-number step for the display constructor stream — locked so
  // user-level \stepcounter wrappers can't intercept it (see the emitter in
  // lst_process_display's newline handling).
  DefPrimitive!(T_CS!("\\lx@lst@stepnumber"), None, {
    let _ = step_counter("lstnumber", true);
  }, locked => true);
  // Its initializer twin (listings.sty L1516 `\global\c@lstnumber=…`), emitted
  // at the head of every block listing by `lst_process`.
  DefPrimitive!("\\lx@lst@setnumber{Number}", sub[(n)] {
    SetCounter!("lstnumber", n);
  }, locked => true);

  // listings write-file aspect (lstmisc.sty L30-70): `\lst@BeginWriteFile
  // {file}` / `\lst@BeginAlsoWriteFile{file}` tee the NEXT listing bodies
  // into <file> until `\lst@EndWriteFile`. The real implementation hooks the
  // token-scanner (`\lst@Append`); ours tees the captured raw text at
  // display time (see the lstlisting/lstnewenvironment capture sites).
  // Consumers write the example then `\input` it back to EXECUTE it —
  // cnltx-example.sty L702-718 (`\cnltx@source@input@start{\jobname.tmp}`),
  // the bohr/cnltx manual family (32 docs, `\endmdframed` cascade rooted in
  // `undefined:\lst@BeginAlsoWriteFile`).
  // `\lst@WFBegin` (lstmisc.sty L60-64) runs `\immediate\openout\lst@WF=#2`
  // unless `\lst@WFifopen` — every FRESH begin truncates the file, and only
  // the listings within one begin/end span accumulate. forest-doc.sty:59
  // re-begins `\jobname.tmp` per example; without the truncation a frozen
  // `\usepackage[linguistics]{forest}` line was re-`\input` 440× (witness:
  // forest-doc, 1001 errors + TooManyErrors).
  // The aspect's commands are installed under their listings names only when
  // the aspect is required (`require_listings_aspects`): without it real
  // listings leaves `\lst@BeginWriteFile` undefined, and so do we (pst-exa-doc
  // relies on showexpl having required it).
  // `LST@WF@aspect` marks a target listings' own commands opened (`\lst@WFBegin`, lstmisc.sty:50-59), whose
  // listings run `\lst@WFDeInit` (`lst_deinit`); tcolorbox's tee below never calls `\lst@WFBegin`.
  DefPrimitive!("\\lx@lst@BeginWriteFile{}", sub[(file)] {
    let f = do_expand(file)?.to_string();
    lst_writefile_open(f.trim(), false, true);
  });
  DefPrimitive!("\\lx@lst@BeginAlsoWriteFile{}", sub[(file)] {
    let f = do_expand(file)?.to_string();
    lst_writefile_open(f.trim(), true, true);
  });
  DefPrimitive!(T_CS!("\\lx@lst@EndWriteFile"), None, {
    assign_value("LST@WF@file", Stored::String(pin("")), Some(Scope::Global));
    assign_value("LST@WF@aspect", Stored::from(false), Some(Scope::Global));
  });
  // Catcode-robust aliases for injection into GENERATED env start/end code
  // that gets tokenized under DOCUMENT catcodes (tcolorbox
  // tcb_listing_startend): at a document-level `\newtcblisting` call `@` is
  // OTHER, which would split `\lst@BeginAlsoWriteFile` into `\lst` + text
  // (witness: doc-level `use counter`/`listing file` min-repro). The tee is
  // our tcolorbox binding's own, so it needs no aspect.
  DefPrimitive!("\\lxlstbeginwritefile{}", sub[(file)] {
    let f = do_expand(file)?.to_string();
    lst_writefile_open(f.trim(), true, false);
  });
  DefMacro!("\\lxlstendwritefile", "\\lx@lst@EndWriteFile");
  // listings.sty:2294-2309: a package option names an aspect to load
  // (`\RequirePackage[writefile]{listings}`, lstdoc.sty:14); `!<aspect>` drops one.
  DeclareOption!(None, {
    require_listings_aspects(&Expand!(T_CS!("\\CurrentOption")).to_string());
  });
  ProcessOptions!();
  DefKeyVal!("LST", "resetmargins", "");
  DefKeyVal!("LST", "breaklines", "", "true");
  DefKeyVal!("LST", "prebreak", "");
  DefKeyVal!("LST", "postbreak", "");
  DefKeyVal!("LST", "breakindent", "");
  DefKeyVal!("LST", "breakautoindent", "", "true");
  DefKeyVal!("LST", "breakatwhitespace", "", "true");
  DefKeyVal!("LST", "tabs", "");
  // listings language-style internal keys (lstlang*.sty / language=...
  // declarations). Perl listings.sty.ltxml leaves them unregistered;
  // Rust-only divergence paired with `21e730e71e` Info→Warn promotion.
  DefKeyVal!("LST", "procnamekeys", "");
  DefKeyVal!("LST", "moreprocnamekeys", "");
  DefKeyVal!("LST", "MoreSelectCharTable", "");

  // 4.11 Frames
  DefKeyVal!("LST", "frame", "");
  DefKeyVal!("LST", "framearound", "");
  DefKeyVal!("LST", "framesep", "");
  DefKeyVal!("LST", "rulesep", "");
  DefKeyVal!("LST", "framerule", "");
  DefKeyVal!("LST", "framexleftmargin", "");
  DefKeyVal!("LST", "framexrightmargin", "");
  DefKeyVal!("LST", "framextopmargin", "");
  DefKeyVal!("LST", "framexbottommargin", "");
  DefKeyVal!("LST", "backgroundcolor", "");
  DefKeyVal!("LST", "rulecolor", "");
  DefKeyVal!("LST", "fillcolor", "");
  DefKeyVal!("LST", "rulesepcolor", "");
  DefKeyVal!("LST", "frameround", "");
  DefKeyVal!("LST", "frameshape", "");

  // 4.12 Indexing
  DefKeyVal!("LST", "index", "");
  DefKeyVal!("LST", "moreindex", "");
  DefKeyVal!("LST", "deleteindex", "");
  DefKeyVal!("LST", "indexstyle", "");
  DefMacro!("\\lstindexmacro{}", "\\index{{\\ttfamily #1}}");

  // 4.13 Column alignment
  DefKeyVal!("LST", "columns", "");
  DefKeyVal!("LST", "flexiblecolumns", "", "true");
  DefKeyVal!("LST", "keepspaces", "", "true");
  DefKeyVal!("LST", "basewidth", "");
  DefKeyVal!("LST", "fontadjust", "", "true");

  // 4.14 Escaping to LaTeX
  DefKeyVal!("LST", "texcl", "", "true");
  DefKeyVal!("LST", "mathescape", "", "true");
  DefKeyVal!("LST", "escapechar", "");
  DefKeyVal!("LST", "escapeinside", "");
  DefKeyVal!("LST", "escapebegin", "");
  // Not listings': minted's listings read their escapes as Pygments does (`lst_process`; minted_sty.rs).
  DefKeyVal!("LST", "lx@pygments", "", "true");
  DefKeyVal!("LST", "escapeend", "");

  // 4.15 Interface to fancyvrb
  DefKeyVal!("LST", "fancyvrb", "", "true");
  DefKeyVal!("LST", "fvcmdparams", "");
  DefKeyVal!("LST", "morefvcmdparams", "");

  //======================================================================
  // Region 8: KeyVal definitions part 2 (Perl lines 1098-1231)
  //======================================================================

  // 4.17 Language definitions
  DefKeyVal!("LST", "keywordprefix", "");
  DefKeyVal!("LST", "keywords", "Semiverbatim");
  DefKeyVal!("LST", "morekeywords", "Semiverbatim");
  DefKeyVal!("LST", "deletekeywords", "Semiverbatim");
  DefKeyVal!("LST", "ndkeywords", "Semiverbatim");
  DefKeyVal!("LST", "morendkeywords", "Semiverbatim");
  DefKeyVal!("LST", "deletendkeywords", "Semiverbatim");
  DefKeyVal!("LST", "texcs", "");
  DefKeyVal!("LST", "moretexcs", "");
  DefKeyVal!("LST", "deletetexcs", "");
  DefKeyVal!("LST", "directives", "Semiverbatim");
  DefKeyVal!("LST", "moredirectives", "Semiverbatim");
  DefKeyVal!("LST", "deletedirectives", "Semiverbatim");
  DefKeyVal!("LST", "sensitive", "", "true");
  DefKeyVal!("LST", "alsoletter", "");
  DefKeyVal!("LST", "alsodigit", "");
  DefKeyVal!("LST", "alsoother", "");
  DefKeyVal!("LST", "otherkeywords", "");

  // Tags and strings and comments
  DefKeyVal!("LST", "tag", "");
  DefKeyVal!("LST", "string", "");
  DefKeyVal!("LST", "morestring", "");
  DefKeyVal!("LST", "deletestring", "");
  DefKeyVal!("LST", "comment", "");
  DefKeyVal!("LST", "morecomment", "");
  DefKeyVal!("LST", "deletecomment", "");
  DefKeyVal!("LST", "keywordcomment", "");
  DefKeyVal!("LST", "morekeywordcomment", "");
  DefKeyVal!("LST", "deletekeywordcomment", "");
  DefKeyVal!("LST", "keywordcommentsemicolon", "");
  DefKeyVal!("LST", "podcomment", "", "true");
  DefKeyVal!("LST", "linerange", "");
  DefKeyVal!("LST", "consecutivenumbers", "", "true");
  for key in ["rangeprefix", "rangesuffix", "rangebeginprefix", "rangebeginsuffix", "rangeendprefix", "rangeendsuffix"] {
    DefKeyVal!("LST", key, "");
  }
  DefKeyVal!("LST", "includerangemarker", "", "true");
  DefPrimitive!("\\lst@@rangeprefix Until:\\end", sub[args] { named_ranges::set_both("prefix", &args[0]); });
  DefPrimitive!("\\lst@@rangesuffix Until:\\end", sub[args] { named_ranges::set_both("suffix", &args[0]); });
  DefKeyVal!("LST", "literate", "");

  // \lstdefinestyle — define a named style; its keys are read under `\lst@setcatcodes` (listings.sty:302 by
  // lstmisc.sty:893-895 `\lst@DefDriver`).
  let style_keys = lst_setcatcodes_params("RequiredKeyVals:LST", &T_CS!("\\lstdefinestyle"))?;
  DefPrimitive!("\\lstdefinestyle{}", sub[args] {
    let style = args.into_iter().next().unwrap_or_default().to_string();
    let Some(args) = lst_read_under_setcatcodes(T_CS!("\\lstdefinestyle"), false, &style_keys)? else {
      return Ok(Vec::new());
    };
    let kv: Option<KeyVals> = args.into_iter().next().unwrap_or_default().into();
    let style_name = style.to_uppercase().replace(char::is_whitespace, "");
    let key = s!("LST@STYLE@{style_name}");
    assign_value(&key, Stored::from(kv.unwrap_or_default()), None);
  });

  // \lstdefinelanguage — define a language
  // Perl: \@lstdefinelanguage [dialect]{language}[base_dialect]{base_language} ... RequiredKeyVals:LST [aspects]
  // A base language is selected before the language's own keys, as listings.sty:319's `\lst@XDefDriver` stores
  // `alsolanguage=[<base dialect>]<base>,<keys>`: kept beside the keys as `<name>@base`, activated first by
  // `lst_activate_language`. Perl appends `language=…` to the keys, whose clearing then drops the language's own
  // keywords and delimiters (C++'s `class`, Fortran 95's `!` comments).
  // From the base dialect on, the arguments are read under `\lst@setcatcodes` (listings.sty:302 by
  // lstmisc.sty:907-909), up to the aspects read after its `\endgroup` (:308-309).
  let language_args = lst_setcatcodes_params("[]{} SkipSpaces RequiredKeyVals:LST", &T_CS!("\\@lstdefinelanguage"))?;
  DefPrimitive!("\\@lstdefinelanguage []{}", sub[args] {
    let mut args = args.into_iter();
    let dialect: Option<Tokens> = args.next().unwrap_or_default().into();
    let language = args.next().unwrap_or_default().to_string();
    let Some(args) = lst_read_under_setcatcodes(T_CS!("\\lstdefinelanguage"), false, &language_args)? else {
      return Ok(Vec::new());
    };
    let mut args = args.into_iter();
    let base_dialect: Option<Tokens> = args.next().unwrap_or_default().into();
    let base_language = args.next().unwrap_or_default().to_string();
    let kv: KeyVals = Option::<KeyVals>::from(args.next().unwrap_or_default()).unwrap_or_default();
    read_optional(None)?;
    let lang = language.to_uppercase().replace(char::is_whitespace, "");
    let mut name = s!("LST@LANGUAGE@{lang}");
    let dialect_str = dialect.map(|d| d.to_string()).unwrap_or_default();
    if !dialect_str.is_empty() {
      let d = dialect_str.to_uppercase().replace(char::is_whitespace, "");
      name = s!("{name}${d}");
    }
    let base_lang_str = base_language;
    let (base, base_dialect) = if base_lang_str.trim().is_empty() {
      (Stored::default(), Stored::default())
    } else {
      let base_dialect = base_dialect.map(|d| d.to_string()).unwrap_or_default();
      (Stored::String(pin(&base_lang_str)), Stored::String(pin(&base_dialect)))
    };
    assign_value(&s!("{name}@base"), base, Some(Scope::Global));
    assign_value(&s!("{name}@basedialect"), base_dialect, Some(Scope::Global));
    assign_value(&name, Stored::from(kv), Some(Scope::Global));
  });
  DefMacro!("\\lstdefinelanguage []{}",
    "\\@ifnextchar[{\\@lstdefinelanguage[#1]{#2}}{\\@lstdefinelanguage[#1]{#2}[]{}}");
  Let!(T_CS!("\\lst@definelanguage"), T_CS!("\\lstdefinelanguage"));
  // The empty language (lstmisc.sty:910), so `language={}` is found and clears.
  RawTeX!(r"\lstdefinelanguage{}{}");

  def_primitive_noop("\\lstalias []{} []{}")?;
  def_primitive_noop("\\lstloadlanguages Semiverbatim")?;

  //======================================================================
  // Region 9 constructors: Listing line structure
  //======================================================================

  DefConstructor!("\\@lst@startline{}",
    "<ltx:listingline xml:id='#id' _noligatures='1'>#1",
    properties => sub[args] {
      line_labels::start_line(args.first().and_then(Option::as_ref))?;
      let mut props = RefStepID!("lstnumber")?;
      // The line's metrics where they are in force, after the listing's `basicstyle` (`\footnotesize` makes
      // `\baselineskip` 9.5pt), for the block's size ([`lst_block_size`]).
      for (key, register) in [("lst_baselineskip", "\\baselineskip"), ("lst_linewidth", "\\linewidth")] {
        if let Ok(Some(value)) = lookup_register(register, Vec::new()) {
          props.insert(key, Stored::Dimension(Dimension::new(value.value_of())));
        }
      }
      Ok(props)
    });
  DefConstructor!("\\@lst@endline", "</ltx:listingline>");
  // Text a `basicstyle` prints stands above the code, a paragraph of its own (`\lst@basicstyle` in `\lst@Init`,
  // listings.sty:1384): a line that opens by itself, as text before an algorithm's first line (2510.19885, 1802.02538).
  Tag!("ltx:listingline", auto_open => true, after_open => sub[document, line] {
    if line.has_attribute("_autoopened") {
      document.add_class(line, "ltx_listingline_paragraph")?;
    }
  });
  DefConstructor!("\\lx@lst@end@text@line", sub[document] {
      if algorithmicx_sty::open_line(document).is_some_and(|line| line.has_attribute("_autoopened")) {
        document.maybe_close_element("ltx:listingline")?;
      }
    },
    reversion => "");
  DefConstructor!("\\@lst@linenumber{}",
    "<ltx:tags><ltx:tag>#1</ltx:tag></ltx:tags>");
  DefConstructor!("\\@lst@visible@space", "\u{2423}",
    enter_horizontal => true);

  // Literate replacement
  DefConstructor!("\\@listingLiterate {}",
    "<ltx:text class='ltx_lst_literate' _noautoclose='1'>#1</ltx:text>",
    enter_horizontal => true, sizer => "#1");

  // Keyword styling
  // Sized by the keyword's text, as listings sets it; Perl's `sizer => '#1'` measures the class name (KPE #1389).
  DefConstructor!("\\@listingKeyword Semiverbatim {}",
    "?#class(<ltx:text class='ltx_lst_#class' _noautoclose='1'>#2</ltx:text>)(#2)",
    enter_horizontal => true, sizer => "#2");

  // Group styling — wraps a class of tokens. Sized by its text alone (Perl listings.sty.ltxml:1514): the class
  // name measured as text made each identifier ~76pt wide, overflowing an xy cell (2410.03560).
  DefConstructor!("\\@listingGroup Semiverbatim {}",
    "<ltx:text class='#1'>#2",
    enter_horizontal => true, sizer => "#2",
    after_construct => sub[document, _whatsit] {
      // Close the group's own text, the first non-fontswitch ancestor (Perl listings.sty.ltxml:1508-1518 states the
      // intent; its closeElement walks past the line and tears the listing, KPE #1357, 2312.11805). Not a text: it
      // auto-closed at an earlier `</ltx:listingline>`, so nothing is left to close.
      let mut node = document.get_element();
      while let Some(text) = node.as_ref().filter(|n| {
        document::get_node_qname(n) == pin!("ltx:text") && n.has_attribute("_fontswitch")
      }) {
        node = text.get_parent();
      }
      if let Some(text) = node.filter(|n| document::get_node_qname(n) == pin!("ltx:text")) {
        document.close_node(&text)?;
      }
    });

  //======================================================================
  // Region 7 continued: \lst@@ handler macros
  //======================================================================

  // Style handler — Perl: lstActivate($values) from LST@STYLE@name
  // \lstdefinestyle stores as Stored::KeyVals, so match both KeyVals and Tokens
  DefMacro!("\\lst@@style Until:\\end", sub [args] {
    let s = args[0].to_string().to_uppercase().replace(char::is_whitespace, "");
    let key = s!("LST@STYLE@{s}");
    if let Some(stored) = lookup_value(&key) {
      match stored {
        Stored::KeyVals(kv) => lst_activate(Some(&kv)),
        Stored::Tokens(kv_tokens) => { let _ = digest(kv_tokens); },
        _ => {},
      }
    }
    Tokens!()
  });

  // Language handler
  DefMacro!("\\lst@@language [] Until:\\end", sub [args] {
    // Perl: lstClearLanguage(); lstActivateLanguage($_[2], $_[1]);
    let lang = args[1].to_string().to_uppercase().replace(char::is_whitespace, "");
    assign_value("LST@language", Stored::String(pin(&lang)), None);
    let dialect = args[0].clone().owned_tokens()
      .map(|t| t.to_string().trim().to_string())
      .filter(|s| !s.is_empty());
    // listings runs the SetLanguage hook only for a language it finds (lstmisc.sty:911-916, `\lst@LAS`); Perl
    // clears for any.
    if lst_language_definition(&lang, dialect.as_deref()).is_some() {
      lst_clear_language();
    }
    lst_activate_language(&lang, dialect.as_deref());
    Tokens!()
  });

  DefConstructor!("\\lst@@@set@language",
    sub[document, _args, props] {
      let lang = props.get("language").map(|v| v.to_string()).unwrap_or_default();
      if !lang.is_empty() {
        // Perl: $lang = "$2_$1" if $lang =~ /^\[([^\]]*)\](.*)$/;
        let lang = if lang.starts_with('[') {
          if let Some(close) = lang.find(']') {
            let dialect = &lang[1..close];
            let base = &lang[close + 1..];
            format!("{base}_{dialect}")
          } else { lang }
        } else { lang };
        document.add_class(&mut document.get_element().unwrap(), &s!("ltx_lst_language_{lang}"))?;
      }
    },
    reversion => "",
    properties => {
      let lang = lst_get_literal("language");
      stored_map!("language" => Stored::String(pin(&lang)))
    });

  DefMacro!("\\lst@@alsolanguage [] Until:\\end", sub [args] {
    let lang = args[1].to_string().to_uppercase().replace(char::is_whitespace, "");
    let dialect = args[0].clone().owned_tokens()
      .map(|t| t.to_string().trim().to_string())
      .filter(|s| !s.is_empty());
    lst_activate_language(&lang, dialect.as_deref());
    Tokens!()
  });

  DefMacro!("\\lst@@defaultdialect[] Until:\\end", sub [args] {
    let lang = args[1].to_string().to_uppercase().replace(char::is_whitespace, "");
    let key = s!("LSTDD@{lang}");
    let dialect_tokens = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    assign_value(&key, Stored::Tokens(dialect_tokens), None);
    Tokens!()
  });

  // Appearance style handlers
  DefMacro!("\\lst@@identifierstyle Until:\\end", sub [args] {
    lst_set_class_style("identifiers", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@commentstyle Until:\\end", sub [args] {
    lst_set_class_style("comments", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@stringstyle Until:\\end", sub [args] {
    lst_set_class_style("strings", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@keywordstyle [Number] OptionalMatch:* Until:\\end", sub [args] {
    let class = lst_class_name("keywords", args[0].to_string().parse().ok());
    lst_set_class_style(&class, args[2].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@ndkeywordstyle Until:\\end", sub [args] {
    lst_set_class_style("keywords2", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@texcsstyle OptionalMatch:* [Number] Until:\\end", sub [args] {
    // Perl: excludeslash => !$_[1] — when * is NOT present, excludeslash is true
    let star_present = !args[0].is_empty();
    let class = lst_class_name("texcss", args[1].to_string().parse().ok());
    let exclude = if star_present { "false" } else { "true" };
    lst_set_class_style(&class, args[2].clone().owned_tokens(), vec![("excludeslash", exclude)]);
    Tokens!()
  });
  DefMacro!("\\lst@@directivestyle Until:\\end", sub [args] {
    lst_set_class_style("directives", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@tagstyle Until:\\end", sub [args] {
    lst_set_class_style("tags", args[0].clone().owned_tokens(), vec![]);
    Tokens!()
  });
  DefMacro!("\\lst@@emphstyle [Number] Until:\\end", sub [args] {
    let class = lst_class_name("emph", args[0].to_string().parse().ok());
    lst_set_class_style(&class, args[1].clone().owned_tokens(), vec![]);
    Tokens!()
  });

  // Keyword handlers
  DefMacro!("\\lst@@keywords [Number] Until:\\end", sub [args] {
    let class = lst_class_name("keywords", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_set_class_words(&class, &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@morekeywords [Number] Until:\\end", sub [args] {
    let class = lst_class_name("keywords", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_add_class_words(&class, &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@deletekeywords [Number] Until:\\end", sub [args] {
    let class = lst_class_name("keywords", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_delete_class_words(&class, &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@ndkeywords Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_set_class_words("keywords2", &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@morendkeywords Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_add_class_words("keywords2", &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@deletendkeywords Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_delete_class_words("keywords2", &words, None);
    Tokens!()
  });

  // TeX CS keywords
  DefMacro!("\\lst@@texcs [Number] Until:\\end", sub [args] {
    let words = args[1].clone().owned_tokens();
    // (none with an empty list: lstmisc.sty:747 `\ifx\@empty\lst@texcs`)
    let any = words.as_ref().is_some_and(|words| !words.is_empty());
    assign_value("LST@TEXCS", Stored::Bool(any), None);
    lst_set_class_words("texcss", &words, Some("\\"));
    Tokens!()
  });
  DefMacro!("\\lst@@moretexcs [Number] Until:\\end", sub [args] {
    assign_value("LST@TEXCS", Stored::Bool(true), None);
    let words = args[1].clone().owned_tokens();
    lst_add_class_words("texcss", &words, Some("\\"));
    Tokens!()
  });
  DefMacro!("\\lst@@deletetexcs [Number] Until:\\end", sub [args] {
    let words = args[1].clone().owned_tokens();
    lst_delete_class_words("texcss", &words, Some("\\"));
    Tokens!()
  });

  // Directives
  DefMacro!("\\lst@@directives Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_set_class_words("directives", &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@moredirectives Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_add_class_words("directives", &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@deletedirectives Until:\\end", sub [args] {
    let words = args[0].clone().owned_tokens();
    lst_delete_class_words("directives", &words, None);
    Tokens!()
  });

  // Emph
  DefMacro!("\\lst@@emph [Number] Until:\\end", sub [args] {
    let class = lst_class_name("emph", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_set_class_words(&class, &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@moreemph [Number] Until:\\end", sub [args] {
    let class = lst_class_name("emph", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_add_class_words(&class, &words, None);
    Tokens!()
  });
  DefMacro!("\\lst@@deleteemph [Number] Until:\\end", sub [args] {
    let class = lst_class_name("emph", args[0].to_string().parse().ok());
    let words = args[1].clone().owned_tokens();
    lst_delete_class_words(&class, &words, None);
    Tokens!()
  });

  // Character class handlers
  DefMacro!("\\lst@@alsoletter Until:\\end", sub [args] {
    let chars = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    lst_set_character_class("letter", &chars);
    Tokens!()
  });
  DefMacro!("\\lst@@alsodigit Until:\\end", sub [args] {
    let chars = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    lst_set_character_class("digit", &chars);
    Tokens!()
  });
  DefMacro!("\\lst@@alsoother Until:\\end", sub [args] {
    let chars = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    lst_set_character_class("other", &chars);
    Tokens!()
  });

  // Comment/String/Delimiter handlers
  // Perl: lstAddDelimiter('comment', $_[1], 'commentstyle', $_[3])
  DefMacro!("\\lst@@comment [] [] Until:\\end", sub [args] {
    let delims = args[2].clone().owned_tokens();
    lst_delete_delimiters_of_kind("comment", None);
    lst_add_delimiter("comment", &args[0].to_string(), "commentstyle", delims, false);
    Tokens!()
  });
  // `deletecomment=[<type>]` / `[<type>]<delim>` (Perl: no handler). The comment key's second option is its style.
  DefMacro!("\\lst@@deletecomment [] [] Until:\\end", sub [args] {
    lst_delete_delimiter_of("comment", &args[0].to_string(), args[2].clone().owned_tokens());
    Tokens!()
  });
  DefMacro!("\\lst@@morecomment [] [] Until:\\end", sub [args] {
    let delims = args[2].clone().owned_tokens();
    lst_add_delimiter("comment", &args[0].to_string(), "commentstyle", delims, false);
    Tokens!()
  });
  // Perl: lstAddDelimiter('string', $_[1], 'stringstyle', $_[2]). Plain `string=` (and `comment=`) first deletes
  // every string (comment): listings.sty `\lst@Delim@delim`'s `\lst@Delim@delall{#2}` (Perl adds only).
  DefMacro!("\\lst@@string [] Until:\\end", sub [args] {
    let delims = args[1].clone().owned_tokens();
    lst_delete_delimiters_of_kind("string", None);
    lst_add_delimiter("string", &args[0].to_string(), "stringstyle", delims, false);
    Tokens!()
  });
  DefMacro!("\\lst@@morestring [] Until:\\end", sub [args] {
    let delims = args[1].clone().owned_tokens();
    lst_add_delimiter("string", &args[0].to_string(), "stringstyle", delims, false);
    Tokens!()
  });
  // `deletestring=[<type>]` / `[<type>]<delim>` (Perl: no handler).
  DefMacro!("\\lst@@deletestring [] Until:\\end", sub [args] {
    lst_delete_delimiter_of("string", &args[0].to_string(), args[1].clone().owned_tokens());
    Tokens!()
  });
  // Perl: lstAddDelimiter('delimiter', $_[3], $_[4], $_[5], ...)
  // Perl listings.sty.ltxml:821-830
  //   DefMacro('\lst@@delim OptionalMatch:* OptionalMatch:* [] [] Until:\end', sub {
  //     lstAddDelimiter('delimiter', $_[3], $_[4], $_[5],
  //       ($_[1] ? (recursive => 1) : ()),
  //       ($_[2] ? (cummulative => 1) : ())); });
  // First `*` => recursive (other delimiters still match inside). We deliberately
  // do NOT propagate `args[0].is_some()` here because the default `alsoletter`
  // set bundles `@`, `$`, `_` with the alphabet, and recursive ID_RE matching
  // then greedily swallows the closing delim character (e.g. `>@`-as-identifier
  // for `\moredelim=**[is]…{@}{@}` in tests/tikz/various_colors.tex). Perl has
  // the same latent ID_RE bug; until it is patched upstream (or sidestepped by
  // delimiter-aware character-class scoping) we keep the recursive=false
  // behavior that this test corpus relies on. Tracked as a parity follow-up.
  // Plain `delim=` first deletes every delimiter, directives included (listings.sty:1328-1335 `\lst@DelimKey`,
  // `\lst@Delim@delall{Delim}`); `deletedelim` deletes as `deletecomment` does (Perl: neither).
  DefMacro!("\\lst@@delim OptionalMatch:* OptionalMatch:* [] [] Until:\\end", sub [args] {
    let delims = args[4].clone().owned_tokens();
    lst_delete_delimiters_of_kind("delimiter", None);
    lst_add_delimiter("delimiter", &args[2].to_string(), &args[3].to_string(), delims, false);
    Tokens!()
  });
  DefMacro!("\\lst@@deletedelim OptionalMatch:* OptionalMatch:* [] [] Until:\\end", sub [args] {
    lst_delete_delimiter_of("delimiter", &args[2].to_string(), args[4].clone().owned_tokens());
    Tokens!()
  });
  DefMacro!("\\lst@@moredelim OptionalMatch:* OptionalMatch:* [] [] Until:\\end", sub [args] {
    let delims = args[4].clone().owned_tokens();
    lst_add_delimiter("delimiter", &args[2].to_string(), &args[3].to_string(), delims, false);
    Tokens!()
  });

  DefConstructor!("\\lst@@@set@numbers",
    sub[document, _args, props] {
      let position = props.get("position").map(|v| v.to_string()).unwrap_or_default();
      if position != "none" && !position.is_empty() {
        document.add_class(&mut document.get_element().unwrap(), &s!("ltx_lst_numbers_{position}"))?;
      }
    },
    reversion => "",
    properties => {
      let position = lst_get_literal("numbers");
      stored_map!("position" => Stored::String(pin(&position)))
    });

  colours::define()?;

  // Extended chars handler — Perl: listings.sty.ltxml L836-845
  // Adds/removes characters 128-255 from the letter class
  DefMacro!("\\lst@@extendedchars Until:\\end", sub [args] {
    let val = args[0].to_string();
    let enable = val == "true";
    for code in 128u32..=255 {
      if let Some(ch) = char::from_u32(code) {
        let escaped = regex::escape(&ch.to_string());
        let key = s!("LST_CHAR@letter@{escaped}");
        if enable {
          assign_value(&key, Stored::Bool(true), None);
        } else {
          assign_value(&key, Stored::None, None);
        }
      }
    }
    Tokens!()
  });

  // mathescape handler
  DefMacro!("\\lst@@mathescape Until:\\end", sub [args] {
    if args[0].eq_text("true") {
      set_escape(MATH, Some(("$", "$")));
      assign_value("LST_CLASSES@mathescape@begin",
        Stored::Tokens(Tokens::new(vec![T_MATH!()])), None);
      assign_value("LST_CLASSES@mathescape@end",
        Stored::Tokens(Tokens::new(vec![T_MATH!()])), None);
      // Perl: delete LookupValue('LST_CHARACTERS')->{letter}{'\$'}
      assign_value("LST_CHAR@letter@\\$", Stored::None, None);
    } else {
      // Perl: delete(LookupValue('LST_DELIMITERS')->{'$'})
      set_escape(MATH, None);
    }
    Tokens!()
  });

  // escapechar handler
  // An escape's TeX, read where the listing digests it (`tokenize_balanced`) under listings' catcodes (`held`). Its active
  // `^^M`, `\lst@MProcessListing` (listings.sty:1791, :1839), prints nothing, and what reads to a line's end finds it
  // (fancyvrb.sty:367; 2410.12375, 2501.08120; OXIDIZED_DESIGN_DIVERGENCES #1320). Mouth, not State: 2303.07142.
  DefPrimitive!("\\lx@lst@escape{}{}", sub[(id, held)] {
    if let Some(text) = lookup_value(&s!("lx@lst@escape@{}", id.to_string())) {
      let text = text.to_string();
      if !text.is_empty() {
        let held: Vec<(char, Catcode)> = held
          .to_string()
          .chars()
          .map(|ch| match ch {
            '\r' => (ch, Catcode::ACTIVE),
            '@' => (ch, Catcode::LETTER),
            _ => (ch, Catcode::OTHER),
          })
          .collect();
        Let!(T_ACTIVE!('\r'), T_CS!("\\@empty"));
        open_mouth_with(Mouth::excerpt(&text, &held)?, true, BalancedBoundary::Opaque);
      }
    }
  });
  DefMacro!("\\lst@@escapechar Until:\\end", sub [args] {
    let esc = lst_deslash(&args[0].to_string());
    // `escapechar={}` CLEARS an inherited escape (listings' `\lst@@escapechar`
    // re-lets the delimiter table; `\lstinputlisting[escapechar={}]` after a
    // `\lstset{escapechar=*}` otherwise kept `*` live and executed a
    // `\typeout{* Missing: \PAX@file}` as LaTeX — newpax, `\PAX` undefined).
    // Perl's listings.sty.ltxml:1069 has the same latent gap (SHARED).
    // Guard: `perfect_kernel_batch56::listings_escapechar_empty_clears`.
    set_escape(EVALUATE, (!esc.is_empty()).then_some((esc.as_str(), esc.as_str())));
    if !esc.is_empty() {
      // Perl: delete LookupValue('LST_CHARACTERS')->{letter}{$escapere}
      assign_value(&s!("LST_CHAR@letter@{}", regex::escape(&esc)), Stored::None, None);
    }
    Tokens!()
  });

  // escapeinside handler
  // `escapeinside={}{}` (or an empty value) clears the escape, as listings'
  // `\let\lst@DefEsc\@empty` does before it installs a non-empty pair
  // (lstmisc.sty:343-347). codeanatomy.lstlisting's `\inputlisting`
  // (`escapeinside={}{}`) otherwise kept the preamble's `!…!` escape live, ran
  // the file's `!…!` spans as LaTeX and emptied its listing. Perl's
  // listings.sty.ltxml:1080-1088 has the same gap (SHARED).
  // Guard: `perfect_kernel_batch56::listings_escapeinside_empty_clears`.
  // `\lstKV@TwoArg` (listings.sty:377) puts two empty arguments behind the value: a lone `escapeinside=!` has an empty
  // close, so it installs none and clears the one before it (2510.12702). Perl's second argument takes the sentinel.
  DefMacro!("\\lst@@escapeinside Until:\\end", "\\lst@@escapeinside@#1{}{}\\end");
  DefMacro!("\\lst@@escapeinside@ {} {} Until:\\end", sub [args] {
    let esc1 = lst_deslash(&args[0].to_string());
    let esc2 = lst_deslash(&args[1].to_string());
    // (`{//*}{\^^M}` closes at the line's end: listings manual, "How to escape to LaTeX"; 1712.05406)
    let close = if esc2 == "\r" { LINE_END } else { &esc2 };
    let installs = !esc1.is_empty() && !esc2.is_empty();
    set_escape(EVALUATE, installs.then_some((esc1.as_str(), close)));
    Tokens!()
  });
  // lstmisc.sty:1823-1835: `fancyvrb=true` sets fancyvrb's lines by listings' own command, and `fancyvrb=false` gives the
  // document's back. Listings' puts commands after the line (:1871-1877), so an accent that ends one finds no `}`
  // (2201.04639, 2505.04744, 2505.21353), nor in fvextra's braces around the text (fvextra.sty:2260).
  RawTeX!(r"\def\lstFV@FancyVerbFormatLine#1{\lx@add@cssclass{ltx_verbatim}\FV@ObeyTabs{#1\relax}}
\def\lstFV@FancyVerbFormatText#1{\lstFV@FVFT{#1\relax}}
\def\lstFV@fancyvrb{\lst@iffancyvrb
  \ifx\FancyVerbFormatLine\lstFV@FancyVerbFormatLine\else
    \let\lstFV@FVFL\FancyVerbFormatLine \let\FancyVerbFormatLine\lstFV@FancyVerbFormatLine
    \let\lstFV@FVFT\FancyVerbFormatText \let\FancyVerbFormatText\lstFV@FancyVerbFormatText\fi
\else\ifx\lstFV@FVFL\@undefined\else
    \let\FancyVerbFormatLine\lstFV@FVFL \let\lstFV@FVFL\@undefined
    \let\FancyVerbFormatText\lstFV@FVFT\fi\fi}
\def\lst@@fancyvrb#1\end{\lstKV@SetIf{#1}\lst@iffancyvrb\ifdefined\FancyVerbFormatLine\lstFV@fancyvrb\fi}");
  DefMacro!("\\lx@lst@value@end", "\\end");
  DefMacro!("\\lst@@escapebegin Until:\\end", sub [args] {
    let val = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    assign_value("LST_CLASSES@evaluate@begin", Stored::Tokens(val), None);
    Tokens!()
  });
  DefMacro!("\\lst@@escapeend Until:\\end", sub [args] {
    let val = args[0].clone().owned_tokens().unwrap_or(Tokens!());
    assign_value("LST_CLASSES@evaluate@end", Stored::Tokens(val), None);
    Tokens!()
  });

  // literate handler — parses {pattern}{replacement}length triples
  // Perl: UnshiftValue(LST_LITERATE => [ToString($pattern), $replacement, $star, $length])
  DefMacro!("\\lst@@literate OptionalMatch:* Until:\\end", sub [args] {
    let protected = args[0].eq_text("*");
    let toks = args[1].clone().owned_tokens().unwrap_or(Tokens!());
    let tokens: Vec<Token> = toks.unlist();
    // The key replaces the earlier set, and an empty value clears it (listings.sty:1342-1344 `\def\lst@literate{#1}`);
    // Perl adds to it (listings.sty.ltxml:1120, KNOWN_PERL_ERRORS 1788).
    assign_value("LST_LITERATE_KEYS", Stored::Tokens(Tokens!()), None);
    let mut i = 0;
    while i < tokens.len() {
      // Skip whitespace
      while i < tokens.len() && tokens[i].get_catcode() == Catcode::SPACE { i += 1; }
      if i >= tokens.len() { break; }
      // Read pattern: balanced group
      if tokens[i].get_catcode() != Catcode::BEGIN { break; }
      let pattern = read_balanced_group(&tokens, &mut i);
      // Skip whitespace
      while i < tokens.len() && tokens[i].get_catcode() == Catcode::SPACE { i += 1; }
      if i >= tokens.len() { break; }
      // Read replacement: balanced group
      if tokens[i].get_catcode() != Catcode::BEGIN { break; }
      let replacement = Tokens::new(read_balanced_group(&tokens, &mut i));
      // Skip whitespace
      while i < tokens.len() && tokens[i].get_catcode() == Catcode::SPACE { i += 1; }
      // Read length (Perl `\lst@@literate` reads it via a third `readArg`, so it
      // is a BALANCED GROUP — listings writes `{key}{replacement}{N}` with the
      // count brace-wrapped). The prior loop stopped at the count's opening `{`
      // and never consumed `{N}`, so `{N}` was re-read as the NEXT pattern,
      // shifting every subsequent triple by one (a count `1` became a key
      // mapping to the next entry's text, e.g. `1 → _argmax`, injecting a bare
      // catcode-8 `_` into the listing → "Script _ can only appear in math
      // mode"). Mirror `readArg`: consume one balanced `{N}` group, or a single
      // bare token if not brace-wrapped. Witness 1501.06715.
      if i < tokens.len() {
        if tokens[i].get_catcode() == Catcode::BEGIN {
          let _ = read_balanced_group(&tokens, &mut i);
        } else {
          i += 1;
        }
      }
      // Each token stands for its character (`\lst@CArgX`, listings.sty:1134; `\lst@MakeActive@` :139-166): a control
      // symbol `\\` is one backslash, so `literate={\\Real}...` matches the source's `\Real` (2305.00594,
      // html_feedback #6486; Perl took the tokens' text, `\\Real`, and never matched).
      let pattern_str: String = pattern.iter().map(|t| lst_deslash(&t.to_string())).collect();
      if !pattern_str.is_empty() {
        // Store as individual entries keyed by pattern
        let key = s!("LST_LIT@{pattern_str}");
        assign_value(&key, Stored::from(replacement.clone()), None);
        let prot_key = s!("LST_LIT@{pattern_str}@protected");
        assign_value(&prot_key, Stored::Bool(protected), None);
        // Add to pattern list
        lst_add_value_locally("LST_LITERATE_KEYS", T_OTHER!(&pattern_str));
      }
    }
    Tokens!()
  });

  // Index handlers (simplified)
  DefMacro!("\\lst@@index [Number] [] Until:\\end", sub [args] {
    let _ = &args;
    Tokens!()
  });
  DefMacro!("\\lst@@moreindex [Number] [] Until:\\end", sub [args] {
    let _ = &args;
    Tokens!()
  });
  DefMacro!("\\lst@@deleteindex [Number] [] Until:\\end", sub [args] {
    let _ = &args;
    Tokens!()
  });
  DefMacro!("\\lst@@indexstyle [Number] Until:\\end", sub [args] {
    let _ = &args;
    Tokens!()
  });

  // Perl: lstAddDelimiter('delimiter', $_[3], 'tagstyle', $_[4],
  //         ($_[1] ? (recursive => 1) : ()),
  //         ($_[2] ? (cummulative => 1) : ())); — listings.sty.ltxml:1201-1204.
  // First `*` => recursive (inner delimiters such as strings still match);
  // second `*` => cumulative (currently unmodelled).
  // A tag is a kind of its own (`\lst@TagKey`, lstmisc.sty:247-252): `tag=` first deletes every tag, and `delim=`
  // deletes none.
  DefMacro!("\\lst@@tag OptionalMatch:* OptionalMatch:* [] Until:\\end", sub [args] {
    let delims = args[3].clone().owned_tokens();
    let recursive = args[0].is_some();
    lst_delete_delimiters_of_kind("tag", None);
    lst_add_delimiter("tag", &args[2].to_string(), "tagstyle", delims, recursive);
    Tokens!()
  });

  //======================================================================
  // Region 10: Configuration (Perl lines 1562-1626)
  //======================================================================

  // Default lstset values
  RawTeX!(r##"\lstset{
 alsoletter={abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ@$\_},
 alsodigit={0123456789},
 alsoother={!"#\%&'()*+,-./:;<=>?[\\]^\{|\}~},
 float=tbp,floatplacement=tbp,aboveskip=\medskipamount,belowskip=\medskipamount,
 lineskip=0pt,boxpos=c,
 print=true,firstline=1,lastline=9999999,showlines=false,emptylines=9999999,gobble=0,
 style={},language={},printpod=false,usekeywordsintag=true,tagstyle={},
 markfirstintag=false,makemacrouse=true,
 basicstyle={},identifierstyle={},commentstyle=\itshape,stringstyle={},
 keywordstyle=\bfseries,classoffset=0,
 emph={},delim={},
 extendedchars=false,inputencoding={},upquote=false,tabsize=8,showtabs=false,
 tabs={},showspaces=false,showstringspaces=true,formfeed=\bigbreak,
 numbers=none,stepnumber=1,numberfirstline=false,numberstyle={},numbersep=10pt,
 numberblanklines=true,firstnumber=auto,name={},consecutivenumbers=true,includerangemarker=true,
 title={},caption={},label={},nolol=false,
 captionpos=t,abovecaptionskip=\smallskipamount,belowcaptionskip=\smallskipamount,
 linewidth=\linewidth,xleftmargin=0pt,xrightmargin=0pt,resetmargins=false,breaklines=false,
 prebreak={},postbreak={},breakindent=20pt,breakautoindent=true,
 frame=none,frameround=ffff,framesep=3pt,rulesep=2pt,framerule=0.4pt,
 framexleftmargin=0pt,framexrightmargin=0pt,framextopmargin=0pt,framexbottommargin=0pt,
 backgroundcolor={},rulecolor={},fillcolor={},rulesepcolor={},
 frameshape={},
 index={},indexstyle=\lstindexmacro,
 columns=[c]fixed,flexiblecolumns=false,keepspaces=false,basewidth={0.6em,0.45em},
 fontadjust=false,texcl=false,mathescape=false,escapechar={},escapeinside={},
 escapebegin={},escapeend={},
 fancyvrb=false,fvcmdparams=\overlay1,morefvcmdparams={},
 ndkeywordstyle=keywordstyle,texcsstyle=keywordstyle,directivestyle=keywordstyle
}"##);

  // Load language configuration files. listings.sty:2315-2316 inputs BOTH
  // `listings.cfg` and the user's `lstlocal.cfg` (`\InputIfFileExists`);
  // Perl (listings.sty.ltxml:1609) and this binding read only the first, so
  // a document shipping its own `lstlocal.cfg` (labyrinth: `\pkgname`,
  // `\meta`, the `{code}` environment) lost every definition in it.
  // Guard: `perfect_kernel_batch56::listings_reads_lstlocal_cfg`.
  InputDefinitions!("listings", extension => Some(Cow::Borrowed("cfg")));
  RawTeX!(r"\InputIfFileExists{lstlocal.cfg}{}{}");

  // Internal macros used by sibling bindings (e.g. cleveref) AND by the
  // lang-file raw loads below (lstlang3.sty in particular calls
  // `\lst@AddToHook{...}{...}` during definition). Define BEFORE the lang
  // loop so the raw .sty files don't error on undefined `\lst@AddToHook`.
  // Driver: 2001.11875 (lstlang3.sty raw-load `\lst@AddToHook` undefined).
  DefMacro!("\\lst@UseHook{}", "\\csname\\@lst hk@#1\\endcsname");
  // listings.sty:354-363 `\lst@AddToHook{<name>}{<code>}` (and `…Exe`, `…AtTop`, :356 — 1904.01009) adds `<code>` to the
  // hook macro `\lsthk@<name>`, creating it first. The binding runs none of listings' hooks, so the code is dropped,
  // but the hook is created as listings creates it, and the hooks listings.sty itself creates (its `\lst@AddToHook{…}`
  // inits) exist: `\lstinline`'s `\lsthk@PreSet\lstset{…}\lsthk@TextStyle` (:1944-1945), which mmacells.sty:634-636
  // calls directly (1705.02863), and lstmisc.sty:1278's `BoxUnsafe`, which a copied `\lst@Init` calls (:1755).
  DefMacro!("\\lst@AddToHook{}{}", "\\@ifundefined{lsthk@#1}{\\expandafter\\gdef\\csname lsthk@#1\\endcsname{}}{}");
  // listings.sty:355-362 `\lst@AddToHookExe` also runs `<code>` at once (`\begingroup\globaldefs\@ne\lst@temp
  // \endgroup`); here it is not executed, only dropped like the hook's (unchanged from 67int10).
  Let!("\\lst@AddToHookExe", "\\lst@AddToHook");
  Let!("\\lst@AddToHookAtTop", "\\lst@AddToHook");
  for hook in ["InitVars", "Init", "InitVarsBOL", "SelectCharTable", "SetLanguage", "EndGroup",
    "PreInit", "PostOutput", "OutputBox", "EveryLine", "EmptyStyle", "EOL", "DeInit", "OutputOther", "Output",
    "OnNewLine", "OnEmptyLine", "ModeTrue", "InitVarsEOL", "InitBOL", "FontAdjust", "ExitVars", "EveryPar",
    "BoxUnsafe"] {
    def_macro_noop(&format!("\\lsthk@{hook}"))?;
  }
  // (a macro: a document may add to the hook)
  DefMacro!("\\lsthk@PreSet", "\\lx@lst@preset");
  DefPrimitive!("\\lx@lst@preset", { lst_preset(); });
  // The two style hooks keep listings.sty:1740-1741's switch (the rest of their code, :1597, :1721, :1737, is caption,
  // float and skip state the binding keeps itself); `lst_style_hook` runs them.
  DefMacro!("\\lsthk@TextStyle", "\\let\\lst@ifdisplaystyle\\iffalse");
  DefMacro!("\\lsthk@DisplayStyle", "\\let\\lst@ifdisplaystyle\\iftrue");
  DefMacro!("\\lst@AddTo {}{}", "\\expandafter\\gdef\\expandafter#1\\expandafter{#1#2}");
  DefMacro!("\\@lst", "lst");

  // Load all language files eagerly
  let lang_files_str = digest(T_CS!("\\lstlanguagefiles"))?.to_string();
  let lang_files: Vec<String> = lang_files_str
    .replace(char::is_whitespace, "")
    .split(',')
    .filter(|s| !s.is_empty())
    .map(|s| s.to_string())
    .collect();
  for file in &lang_files {
    let _ = input_definitions(file, NewDefault!(InputDefinitionOptions, noerror => true));
  }
});

/// The arguments `params` declares, read under listings' `\lst@setcatcodes` (listings.sty:404 `\makeatletter
/// \catcode`\==12`) in a group that ends once they are read: `\lstset` (:402), `\lstdefinestyle` and
/// `\lstdefinelanguage` (:302, lstmisc.sty:893, :907), `\lstinputlisting` (:2069), and each `\lstnewenvironment`
/// environment, `lstlisting` among them (:2206). So `\lstset{basicstyle=\lst@ifdisplaystyle\small\fi}` names one
/// control sequence without `\makeatletter` (2004.10655, 2604.14038, 2406.07700). Tokens already read keep their
/// catcodes, as do `\lstinline`'s options (:1941). Perl reads all of them under the document's (KPE #1416).
/// Read as the call of `cs` reading them (`is_long`): `None` when it is abandoned, a key list cut off by the end of its
/// file (`\lstset@`, `\lstenv@testopt@`; tex.web §392).
fn lst_read_under_setcatcodes(
  cs: Token,
  is_long: bool,
  params: &Parameters,
) -> Result<Option<Vec<ArgWrap>>> {
  lst_read_call_under_setcatcodes(cs, is_long, || params.read_arguments(None))
}

fn lst_read_call_under_setcatcodes(
  cs: Token,
  is_long: bool,
  read: impl FnOnce() -> Result<Vec<ArgWrap>>,
) -> Result<Option<Vec<ArgWrap>>> {
  push_frame();
  assign_catcode('@', Catcode::LETTER, Some(Scope::Local));
  assign_catcode('=', Catcode::OTHER, Some(Scope::Local));
  let args = read_call_arguments_of(cs, is_long, false, || read().map(Some));
  pop_frame()?;
  args
}

/// A listing environment's arguments, [`lst_read_under_setcatcodes`]: its `options`, `default` where
/// [`listing_options_follow`] finds none on the line (`past_line`: nor after it), then the `mandatory` ones.
pub(crate) fn lst_read_environment_arguments(
  cs: Token,
  default: Option<&Tokens>,
  past_line: bool,
  options: &Parameters,
  mandatory: &Parameters,
) -> Result<Option<Vec<ArgWrap>>> {
  lst_read_call_under_setcatcodes(cs, false, || {
    let mut args = if past_line || listing_options_follow()? {
      options.read_arguments(None)?
    } else {
      vec![ArgWrap::None]
    };
    if let (Some(absent @ ArgWrap::None), Some(default)) = (args.first_mut(), default) {
      *absent = ArgWrap::Tokens(default.clone());
    }
    args.extend(mandatory.read_arguments(None)?);
    Ok(args)
  })
}

/// `spec`'s parameters for [`lst_read_under_setcatcodes`], parsed once where `cs` is defined.
fn lst_setcatcodes_params(spec: &str, cs: &Token) -> Result<Parameters> {
  Ok(parse_parameters(spec, cs, true)?.unwrap_or_default())
}

//======================================================================
// Region 5 continued: lstActivate implementation
//======================================================================

/// `\lsthk@PreSet` (listings.sty:1403-1408, :1890): a listing starts without the line range and the `name` an `\lstset`
/// gave the document, before its own options.
pub(crate) fn lst_preset() {
  for (key, value) in [
    ("firstline", "1"),
    ("lastline", "9999999"),
    ("linerange", ""),
    ("name", ""),
  ] {
    assign_value(
      &s!("LST@{key}"),
      Stored::Tokens(Tokens::new(ExplodeText!(value))),
      None,
    );
  }
}

/// Perl: lstActivate — process a set of keyvals, dispatching to \lst@@ handlers.
/// Iterates over pairs, looks up \lst@@KEY macros, digests them for effect,
/// and stores LST@KEY => value in state.
pub(crate) fn lst_activate(kv: Option<&KeyVals>) {
  let kv = match kv {
    Some(kv) => kv,
    None => return,
  };

  // Copy previous LST_ tables into current scope (for grouping effect)
  for table in &[
    "LST_CHARACTERS",
    "LST_CLASSES",
    "LST_WORDS",
    "LST_DELIMITERS",
  ] {
    if let Some(stored) = lookup_value(table) {
      assign_value(table, stored, None);
    }
  }
  // Copy LST_LITERAL
  if let Some(stored) = lookup_value("LST_LITERAL") {
    assign_value("LST_LITERAL", stored, None);
  }

  // Iterate over key-value pairs, in order
  for (key, val) in kv.get_pairs() {
    let val_tokens = lst_un_group(val.clone().owned_tokens());
    let cs = T_CS!(s!("\\lst@@{key}"));
    if has_meaning(&cs) {
      // Defaults for bare keys are already resolved during KeyVals parsing (add_value with
      // use_default). Digest: \lst@@KEY <value> \end
      let mut digest_tokens = vec![cs];
      if let Some(ref val_tks) = val_tokens {
        // (an `\end` in the value, `escapeend=\end{itshape}`, does not end it)
        let end = T_CS!("\\end");
        let of_value = |t: &Token| {
          if *t == end {
            T_CS!("\\lx@lst@value@end")
          } else {
            *t
          }
        };
        digest_tokens.extend(val_tks.unlist_ref().iter().map(of_value));
      }
      digest_tokens.push(T_CS!("\\end"));
      let _ = digest(Tokens::new(digest_tokens));
    }
    // Store LST@KEY => value
    let state_key = s!("LST@{key}");
    match val_tokens {
      Some(tks) => assign_value(&state_key, Stored::Tokens(tks), None),
      None => assign_value(&state_key, Stored::Tokens(Tokens!()), None),
    }
  }
}

/// Perl: lstActivateLanguage — load and activate a language definition.
/// Handles dialect lookup: first checks LSTDD@LANG for default dialect,
/// then looks up LST@LANGUAGE@LANG$DIALECT.
fn lst_activate_language(language: &str, dialect: Option<&str>) {
  lst_activate_language_at(language, dialect, 0);
}

/// `lst_activate_language` with `depth` base languages being selected around it (a language based on itself stops).
fn lst_activate_language_at(language: &str, dialect: Option<&str>, depth: u32) {
  let Some((name, stored)) = lst_language_definition(language, dialect) else {
    return;
  };
  // Its base language first (`\@lstdefinelanguage`), selected as `alsolanguage` selects one.
  if let Some(Stored::String(base)) = lookup_value(&s!("{name}@base")) {
    let base_lang = with(base, |base| {
      base.to_uppercase().replace(char::is_whitespace, "")
    });
    let base_dialect = lookup_value(&s!("{name}@basedialect"))
      .map(|d| d.to_string())
      .unwrap_or_default();
    let base_dialect = base_dialect.trim();
    if depth < 16 {
      lst_activate_language_at(
        &base_lang,
        Some(base_dialect).filter(|d| !d.trim().is_empty()),
        depth + 1,
      );
    } else {
      let lang = language.to_uppercase().replace(char::is_whitespace, "");
      emit_warn(
        "listings",
        "language",
        &format!("language {lang} is based on itself; its base {base_lang} is not selected again"),
      );
    }
  }
  match stored {
    Stored::KeyVals(kv) => {
      // Stored as KeyVals — call lst_activate directly (matches Perl: lstActivate($values))
      lst_activate(Some(&kv));
    },
    Stored::Tokens(kv_tokens) => {
      // Stored as tokens — wrap in \lstset{...} and digest
      let _ = digest(Tokens::new(
        vec![T_CS!("\\lstset")]
          .into_iter()
          .chain(std::iter::once(T_BEGIN!()))
          .chain(kv_tokens.unlist().iter().cloned())
          .chain(std::iter::once(T_END!()))
          .collect(),
      ));
    },
    _ => {},
  }
}

/// The stored definition of `language` in `dialect` (by default its default dialect; the dialect-less definition when
/// the dialect has none): the key it is stored under, and its keys.
fn lst_language_definition(language: &str, dialect: Option<&str>) -> Option<(String, Stored)> {
  let lang = language.to_uppercase().replace(char::is_whitespace, "");
  // Determine dialect: explicit, or from default dialect state
  let dialect_str = match dialect {
    Some(d) if !d.is_empty() => d.to_uppercase().replace(char::is_whitespace, ""),
    _ => {
      let dd_key = s!("LSTDD@{lang}");
      lookup_value(&dd_key)
        .map(|v| {
          v.to_string()
            .to_uppercase()
            .replace(char::is_whitespace, "")
        })
        .unwrap_or_default()
    },
  };
  // Build the lookup key
  let name = if dialect_str.is_empty() {
    s!("LST@LANGUAGE@{lang}")
  } else {
    s!("LST@LANGUAGE@{lang}${dialect_str}")
  };
  // Try to find the language definition, also try without dialect
  match lookup_value(&name) {
    Some(stored) => Some((name, stored)),
    None if !dialect_str.is_empty() => {
      let name = s!("LST@LANGUAGE@{lang}");
      lookup_value(&name).map(|stored| (name, stored))
    },
    None => None,
  }
}

/// `\lst@WFBegin`'s `\immediate\openout` (lstmisc.sty L60-64): arm `file` as
/// the write-file target and truncate it unless a target is already open
/// (`\lst@WFifopen`, cleared by `\lst@EndWriteFile`). `also` keeps the listing
/// displayed; `aspect` marks a target listings' own commands opened.
fn lst_writefile_open(file: &str, also: bool, aspect: bool) {
  // `\openout` names an extension-less file `<name>.tex` (`output_file_name`).
  let file = output_file_name(file);
  if !lst_writefile_armed() {
    vfs_store(&file, "");
  }
  assign_value(
    "LST@WF@file",
    Stored::String(pin(&file)),
    Some(Scope::Global),
  );
  assign_value("LST@WF@also", Stored::from(also), Some(Scope::Global));
  assign_value("LST@WF@aspect", Stored::from(aspect), Some(Scope::Global));
}

/// A write-file target is open (`\lst@WFifopen`): between `\lst@Begin(Also)WriteFile` and `\lst@EndWriteFile`.
fn lst_writefile_armed() -> bool {
  matches!(lookup_value("LST@WF@file"), Some(Stored::String(sym)) if with(sym, |s| !s.is_empty()))
}

/// `line` up to its first unescaped `%` while `%` is a comment character (tex.web
/// §347: catcode 14 ends the line; `\%` is a control symbol). Under doc.sty's
/// `\MakePercentIgnore` (`\DocInput`) `%` is ignored, not a comment: the line is kept.
fn strip_tex_comment(line: &str) -> &str {
  if lookup_catcode('%') != Some(Catcode::COMMENT) {
    return line;
  }
  let mut escaped = false;
  for (at, c) in line.char_indices() {
    if c == '%' && !escaped {
      return &line[..at];
    }
    escaped = !escaped && c == '\\';
  }
  line
}

/// `\lst@RequireAspects{<list>}` (listings.sty:289-291): load the named
/// aspects. Only `writefile` has commands of its own here (lstmisc.sty:30-74
/// `\lst@BeginAspect{writefile}` … `\lst@EndAspect`), installed globally as
/// an aspect's definitions are.
pub(crate) fn require_listings_aspects(aspects: &str) {
  if aspects
    .split(',')
    .any(|aspect| aspect.trim() == "writefile")
  {
    // lstmisc.sty:67-68, once per aspect load: a diverted listing's `\lst@DeInit` is the one defined at this point.
    let wf_deinit = T_CS!("\\lst@WFDeInit");
    if lookup_definition(&wf_deinit).ok().flatten().is_none() {
      Let!(wf_deinit, T_CS!("\\lst@DeInit"), Scope::Global);
    }
    for (name, internal) in [
      ("\\lst@BeginWriteFile", "\\lx@lst@BeginWriteFile"),
      ("\\lst@BeginAlsoWriteFile", "\\lx@lst@BeginAlsoWriteFile"),
      ("\\lst@EndWriteFile", "\\lx@lst@EndWriteFile"),
    ] {
      Let!(T_CS!(name), T_CS!(internal), Scope::Global);
    }
  }
}

/// Write-file tee (lstmisc.sty aspect): when `\lst@BeginWriteFile`/
/// `\lst@BeginAlsoWriteFile` armed a target, append the captured listing
/// text to it. Returns false when the listing should NOT also display
/// (`\lst@BeginWriteFile`, the `\@gobble` output-box variant).
fn lst_writefile_tee(text: &str) -> bool {
  let file = match lookup_value("LST@WF@file") {
    Some(Stored::String(sym)) => with(sym, |s| s.to_string()),
    _ => String::new(),
  };
  if file.is_empty() {
    return true;
  }
  // Virtual store only — `\input`-back consumers (cnltx, incgraph) resolve
  // the written example via the VFS (find_file consults it first). A disk
  // write here landed in the process CWD, not the destination directory
  // (repo-root leakage from test runs). Appends within one begin/end span
  // (`\lst@WFAppend`); `lst_writefile_open` truncates on each fresh begin.
  // Real listings tees through `\lst@Append` (lstmisc.sty:47-64), AFTER the
  // per-line `gobble` was applied, so the written file holds the gobbled
  // text — what `\lst@sampleInput` (lstdoc.sty:187-192) re-inputs as code.
  let gobble = gobble::columns(text);
  let mut gobbled = String::with_capacity(text.len() + 1);
  for line in text.split('\n') {
    let mut line = line.to_string();
    gobble::gobble_line(&mut line, gobble);
    gobbled.push_str(&line);
    gobbled.push('\n');
  }
  let mirrored = vfs_read(&file).unwrap_or_default() + &written::written(&gobbled);
  vfs_store(&file, &mirrored);
  lookup_bool("LST@WF@also")
}
