//! url.sty, with `\Url@FormatString` as text.
//!
//! url.sty:127-133 `\Url@FormatString` sets `\Url@String` in math with the url font so that it may break at the
//! `\Url…Breaks` characters; here, as the binding's `\url`, it is the url font's text (the JOSS/pandoc template's
//! `\href@Urllike`, 1902.08702). Perl defines it not (KNOWN_PERL_ERRORS #752). Guard
//! `perfect_kernel_batch68b::url_format_string_and_tilde`; hyperref's half of the entry is in `hyperref_sty.rs`.
//! (OD #608)
use latexml_engine::hyper_url::without_percent_line_ends;

use crate::prelude::*;

pub static LEADING_BACKSLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\\").unwrap());

/// Set when url.sty is loaded only because the ar5iv preload supplied it at `\begin{document}`
/// (`ar5iv_sty.rs`, OD #588). Where LaTeX's hook system runs `\AtBeginDocument` (every shipped format)
/// no request of the paper's can follow: its `\AtBeginDocument` code runs before the preload's
/// (sect02.rs), and a body `\usepackage` is refused as LaTeX refuses it. Without that hook system
/// (`LATEXML_NODUMP`, a kernel before 2020-10) the preload's step runs first and a paper's
/// `\AtBeginDocument{\usepackage{url}}` finds the flag set (row URLPRELOADHOOKORDER).
pub const SUPPLIED_BY_PRELOAD: &str = "url.sty:supplied_by_preload";

LoadDefinitions!({
  AssignValue!("BASE_URL", "");

  // Ignorable stuff, since we're not doing linebreaks.
  def_macro_noop("\\UrlBreaks")?;
  def_macro_noop("\\UrlBigBreaks")?;
  def_macro_noop("\\UrlNoBreaks")?;
  def_macro_noop("\\UrlOrds")?;
  def_macro_noop("\\UrlSpecials")?;

  // Font style definitions.
  DefMacro!(
    "\\urlstyle{}",
    r#"\expandafter\protect\csname url@#1style\endcsname"#
  );
  // `\lx@fontencoding{ASCII}` (OXIDIZED_DESIGN #144, issue #723): the DISPLAYED url
  // text (`\lx@url@url@nolink`'s `#5`, a `\UrlFont`-wrapped plain arg) is literal
  // catcode-12 characters, so under T1 a `~`/`^` decodes through the fontmap to
  // Bruce Miller's accent glyphs U+02DC/U+02C6 (LaTeXML #2435). A verbatim `\url`/
  // `\path` wants them ASCII (pdflatex renders the literal char). The reader's
  // `begin_semiverbatim` ASCII fontmap covers the Semiverbatim href arg but NOT
  // this separately-digested display arg, so `\UrlFont` selects the identity
  // `ASCII` fontmap itself — `\selectfont` merges only family/series/shape, so the
  // encoding survives the following `\ttfamily`, keeping the typewriter styling.
  // This is exactly the treatment `\verbatim@font` / `Verbatim` / `HyperVerbatim`
  // already apply; Perl loses ASCII here too (SHARED-FAILURE). The encoding is
  // set by `\lx@fontencoding`, the digest primitive `\fontencoding` stands for
  // (Perl TeX_Fonts.pool.ltxml:169), never the public name: a package that
  // re-installs the kernel's checking `\fontencoding` (latex.ltx:10490-10492;
  // luatexja, lltjfont.sty:549-551/573-574) knows no `\T@ASCII` — qworld's 7
  // "Encoding scheme `ASCII' unknown", one per `\url`, and the name leaked as text.
  // Guard: `perfect_kernel_batch59::url_font_survives_a_checking_fontencoding`.
  DefMacro!(
    "\\url@ttstyle",
    "\\def\\UrlFont{\\lx@fontencoding{ASCII}\\ttfamily}"
  );
  DefMacro!(
    "\\url@rmstyle",
    "\\def\\UrlFont{\\lx@fontencoding{ASCII}\\rmfamily}"
  );
  DefMacro!(
    "\\url@sfstyle",
    "\\def\\UrlFont{\\lx@fontencoding{ASCII}\\sffamily}"
  );
  def_macro_noop("\\url@samestyle")?;
  DefMacro!("\\UrlFont", "\\lx@fontencoding{ASCII}\\ttfamily");

  // Bracketting.
  Let!("\\UrlLeft", "\\@empty");
  Let!("\\UrlRight", "\\@empty");

  // \DeclareUrlCommand\cmd{settings}
  // Have this expand into \lx@url@url w/ the declared cmd as arg, so it gets reflected in XML.
  // `\protected`, as `\url` below: every url command keeps whole in a moving
  // argument (url.sty:166 `\Url@unmove`).
  DefMacro!(
    "\\DeclareUrlCommand{}{}",
    r#"\protected\def#1{\begingroup #2\lx@url@url#1}"#
  );

  // This is an extended version of \Url that takes an extra token as 1st arg.
  // That token is the cs that invoked it, so that it can be reflected in the generated XML,
  // as well as used to generate the reversion.
  // In any case, we read the verbatim arg, and build a Whatsit for @@Url
  DefMacro!("\\lx@url@url Token", sub[(cmd)] {
    // url.sty:84 `\let\do\@makeother\dospecials` — every special, `\` first,
    // is literal inside a url (only `{`/`}` stay delimiters, :85). Perl's
    // `StartSemiverbatim('%')` (url.sty.ltxml:50) left `\` an escape, so
    // `\path{C:\localtexmf\tex\}` read `\}` as a control symbol and the
    // balanced read ran to the END OF THE FILE — latex4wp.tex:451 swallowed
    // 87% of the manual into one url. Guard:
    // `perfect_kernel_batch54::url_backslash_is_literal`.
    let specials = vec!['%', '\\', '$', '&', '#', '^', '_', '~'];
    begin_semiverbatim(Some(&specials));
    // `\url`/`\path` requires a following delimiter/argument token; on
    // input-exhaustion `read_token_required` emits the parity "file ended while
    // scanning use of \url" error. Don't panic — unwind the semiverbatim frame
    // and close the `\begingroup` `\url`/`\path` opened, emitting nothing.
    let Some(mut open) = read_token_required(&cmd.to_string())? else {
      end_semiverbatim()?;
      return Ok(Tokens::new(vec![T_CS!("\\endgroup")]));
    };
    let close;
    let url = if open.get_catcode() == Catcode::BEGIN {
      open = T_OTHER!("{");
      close = T_OTHER!("}");
      read_balanced(ExpansionLevel::Off,false,false)?.unwrap_or_default()
    } else {
      // url.sty:88-89 `\Url@y#1`: `\def\@tempa##1#1` ends the url at the delimiter AS READ, its catcode kept, with
      // `{`/`}` made letters, so `\url|{a,|` reads to the next `|` (1906.08946) and `\url https://….html` ends at the
      // next LETTER `h`: "ttps://…." then "tml" (2409.10828; 1503.07894's `{\url www….pdf}` ends at the second `w`).
      // Perl's delimiter, recatcoded OTHER, never meets a letter delimiter and reads to the end of the file.
      assign_catcode('{', Catcode::OTHER, Some(Scope::Local));
      assign_catcode('}', Catcode::OTHER, Some(Scope::Local));
      let ahead = delimiter_ahead(open);
      if ahead != DelimiterAhead::Found {
        // TeX reads on: past an outer `}` "Argument of \@tempa has an extra }" (tex.web §395, then "Paragraph ended
        // before \@tempa was complete", §396), at the input's end "File ended while scanning use of \@tempa" (§338),
        // the rest of the file consumed. Here nothing is read: the text after the delimiter is the document's
        // (OXIDIZED_DESIGN_DIVERGENCES #1287). A character delimiter is used up, as `\Url@y#1` uses it; a control
        // sequence goes back (2103.11008's `\expandafter`).
        end_semiverbatim()?;
        let delim = open.to_string();
        let message = match ahead {
          DelimiterAhead::GroupClosed => s!("Argument of {cmd} has an extra }}: no closing '{delim}' before it"),
          DelimiterAhead::InputEnded => s!("File ended while scanning use of {cmd}: no closing '{delim}'"),
          _ => s!("No closing '{delim}' for {cmd} found within the look-ahead"),
        };
        // Where only the ar5iv preload supplied url.sty (OD #588), a Warning (DG ruling 2026-12-10): arXiv's AutoTeX
        // tried hyperref, which loads url.sty, first and rebuilt without it on any TeX error (2103.11008, 1512.08409).
        if lookup_bool(SUPPLIED_BY_PRELOAD) {
          Warn!("expected", delim, s!("{message}; the ar5iv preload supplied url.sty, which arXiv's build dropped on error"));
        } else {
          Error!("expected", delim, message);
        }
        if open.get_catcode() == Catcode::CS {
          unread_one(open);
        }
        return Ok(Tokens::new(vec![T_CS!("\\endgroup")]));
      }
      close = open;
      let url = read_until_token(close)?;
      open = open.as_other();
      url
    };
    end_semiverbatim()?;
    // (url.sty:248 `\Url@percent`: a `%` that ends a line is none of the address: 1102.4021, 1305.0854)
    let toks : Vec<Token> = without_percent_line_ends(url.unlist()).into_iter()
      .filter(|t| t.get_catcode() != Catcode::SPACE)
      .map(|t| t.as_other()).collect();

    let mut url_wrapped = vec![T_CS!("\\UrlFont"), T_CS!("\\UrlLeft")];
    url_wrapped.extend(toks.clone());
    url_wrapped.push(T_CS!("\\UrlRight"));
    let mut invocation_tokens = Invocation!(T_CS!("\\lx@url@url@nolink"),vec![
        Tokens!(cmd.as_other()),
        Tokens!(open),
        Tokens!(close.as_other()),
        Tokens::new(toks),
        Tokens::new(url_wrapped)]).unlist();
    invocation_tokens.push(T_CS!("\\endgroup"));
    Ok(Tokens::new(invocation_tokens))
  });

  // Define \Url, in case its used; won't be represented as nicely
  DefMacro!("\\Url", {
    unread_one(T_OTHER!("\\Url"));
    Ok(Tokens!(T_CS!("\\lx@url@url")))
  });

  DefConstructor!("\\lx@url@url@nolink Undigested {}{} Semiverbatim {}",// Allow this to work in Math!
    "?#isMath(<ltx:XMWrap class='ltx_nolink #class' href='#href'>#5</ltx:XMWrap>)(<ltx:ref href='#href' class='ltx_nolink #class'>#5</ltx:ref>)",
    properties => sub[args] {
      unref!(args => cmd, _open, _close, url, _formattedurl);
      let ltx_cmd = s!("ltx_{}", LEADING_BACKSLASH_RE.replace(&cmd.to_string(),""));
      Ok(stored_map!(
        "href" => compose_url(&lookup_string("BASE_URL"), &url.to_string(), None),
        // TODO: why was class realized in Perl as "sub" closure here?
        "class"=> ltx_cmd
      ))
    },
    sizer     => "#5",
    enter_horizontal => true,
    reversion => "#1#2#4#3");

  // These are the expansions of \DeclareUrlCommand
  // Only when undefined, as url.sty:204-205 (`\@ifundefined{path}{\DeclareUrlCommand\path…}{}`: picTeX's, or a
  // document's own `\path`, stays; Perl url.sty.ltxml:85 redefines it, KNOWN_PERL_ERRORS #644). Witness 2605.13185:
  // its `\newcommand{\path}{\rho}` was replaced when orcidlink loaded hyperref and so url ("Missing $").
  if !IsDefined!(&T_CS!("\\path")) {
    DefMacro!("\\path", r"\begingroup\urlstyle{tt}\lx@url@url\path", protected => true);
  }
  // `protected`: a `\url` in a moving argument must reach the typeset text
  // whole, as url.sty's own `\Url@unmove` (url.sty:166) writes `\protect\Url`
  // (and hyperref's `\url` is `\DeclareRobustCommand*`, hyperref.sty:4801).
  // Expanded by doc.sty's `\changes` `\protected@edef` (doc.sty:627), ltsect.dtx's
  // `\changes{v1.1b}{…}{Prevent protrusion (\url{https://…})}` reached the
  // glossary entry as `\begingroup` + the reader's internals — mode errors and
  // a runaway that ended source2e early. Same flag as `\href` (hyperref_sty.rs).
  DefMacro!("\\url", r"\begingroup\lx@url@url\url", locked => true, protected => true);

  // \urldef{newcmd}\cmd{arg}
  // Kinda tricky, since we need to get the expansion of \cmd as the value of \newcmd
  // Along with the annoying \endgroup that must balance the one always preceding \Url!
  DefRegister!("\\Urlmuskip", MuGlue::default());
  // 68b (binding gaps G3): url.sty internals documents call. `\UrlTildeSpecial` (:63; 0907.0729 writes it for a
  // `~` in a bibliography URL, pdflatex prints "∼"). `\Url@FormatString` (:127-133) typesets the url string a
  // `\Url` has read into `\Url@String`; a document that sets `\Url@String` and calls it formats its own text as a
  // url (the JOSS/pandoc template's `\href@Urllike`, 1902.08702, 1905.04294, 1905.04768, 1908.01711, 1908.10377,
  // 1910.08562). url.sty sets the string in math with the url font so that it may break at its `\Url…Breaks`
  // characters; here, as this binding's `\url` does, it is the url font's text.
  RawTeX!(
    r"\def\UrlTildeSpecial{\do\~{\raise.45ex\hbox{\m@th$\scriptstyle\sim$}}}\let\Url@force@Tilde\relax
\let\Url@String\@empty
\def\Url@FormatString{\UrlFont\expandafter\UrlLeft\Url@String\UrlRight}"
  );

  // Perl L91-99: \urldef{newcmd}{arg} — takes TWO brace args. The second
  // `{}` lets TeX parse a balanced brace group without expansion, then
  // unreads it back so digest_next_body can digest up through \endgroup.
  // Prior Rust had only one arg `{}` and no unread, so `\urldef\foo{...}`
  // digested whatever followed in the input stream instead of the braced arg.
  DefPrimitive!("\\urldef{}{}", sub[(cmd, start)] {
    // url.sty:185 `\edef#1`: the first token is the command, the rest its parameter text (`\urldef{\wikisurvey2011}`
    // defines `\wikisurvey` delimited by `2011`, which the document's `\wikisurvey2011` then calls; witness 1312.0976).
    let Some((cs, params)) = defined_cs_with_parameters(&cmd)? else {
      return Ok(Vec::new());
    };
    let cmd = cs.to_string();
    unread(start);
    let expansion : Vec<Digested> = digest_next_body(Some(T_CS!("\\endgroup")))?;
    // Rust-only (OXIDIZED_DESIGN_DIVERGENCES #901): what the command prints, as text, kept beside it — a primitive's
    // boxes are no expansion a reader of the frontmatter can look into. A `\urldef`'d address in llncs's shared
    // `\institute` (`\urldef{\mailsa}\path|{mkelly, …}@cs.odu.edu|`, 1307.8067; `\mailk, \mailt`, 1408.0384) is an
    // e-mail line of the row (the reading's, OD #901), not every author's affiliation.
    let text: String = expansion.iter().map(ToString::to_string).collect();
    assign_value(&s!("lx@urldef@text@{cmd}"), url_printed_text(&text), None);
    let body = PrimitiveBody::Closure(Rc::new(move |_args: Vec<ArgWrap>| Ok(expansion.clone())));
    def_primitive(cs, params, Some(body), PrimitiveOptions::default())?;
    Ok(vec![])
  });
});

/// The string a `\url`/`\path` call as written prints (`\path|{a,b}@x.edu|`, `\url{a@x.edu}`): what stands between its
/// delimiters, or the whole of `written` when it is no such call.
fn url_printed_text(written: &str) -> String {
  let Some(rest) = written.strip_prefix('\\') else {
    return written.to_string();
  };
  let rest = rest
    .trim_start_matches(|c: char| c.is_ascii_alphabetic())
    .trim_start();
  let mut chars = rest.chars();
  let Some(open) = chars.next() else {
    return written.to_string();
  };
  let close = if open == '{' { '}' } else { open };
  let inner: &str = chars.as_str();
  let mut depth = 0usize;
  for (at, c) in inner.char_indices() {
    if open == '{' && c == '{' {
      depth += 1;
    } else if c == close {
      if depth == 0 {
        return inner[..at].to_string();
      }
      depth -= 1;
    }
  }
  written.to_string()
}
