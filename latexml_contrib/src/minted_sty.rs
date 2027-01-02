//! minted.sty: code listings through the listings substrate.
//!
//! ## `escapeinside` and a `\label` in code
//!
//! Perl has no minted binding: the raw `minted.sty` (no shell escape) reads the body as LaTeX, so a `\label` in it runs
//! but attaches to no line. Here minted goes through the listings substrate (`<ltx:listing>`, numbered
//! `<ltx:listingline>`s), and `\begin{minted}[opts]{lang}` feeds `opts` through `\lstset{…}`, the activation
//! `\begin{lstlisting}` uses, so `escapeinside`/`mathescape` (shared with listings) take effect and an inline
//! `!$\label{line:x}$!` registers on its line, which `\ref` links to. minted's own keys map to listings' (`linenos`
//! numbers the lines) or are dropped (`style`): `minted_key`. Residual, shared with Perl: the reference
//! shows the line's `xml:id`, not its number, since `\@lst@startline` uses `RefStepID('lstnumber')` (id only) in both
//! (`listings.sty.ltxml:1546`). Witness 2308.03276 (html_feedback #1028; `\begin{minted}[linenos,
//! escapeinside=!!]{python}`, where `\ref{line:world}` was an empty `ltx_missing_label`). Guard
//! `06_cluster_regressions::minted_escapeinside_label_registers_on_the_code_line`. (OD #127)
//!
//! ## minted's options
//!
//! Every minted listing starts from `MINTED_LST_RESET` (minted's, fancyvrb's and listings' defaults), so a document's `\lstset`
//! for its `{lstlisting}`s reaches none. Its `lx@pygments` key makes listings read `escapeinside` and `mathescape` as
//! Pygments does (minted.sty:1005-1019; pygments/formatters/latex.py `LatexEmbeddedLexer`, `format_unencoded`): an
//! escape outside strings (in a comment only without `mathescape`), `$…$` only in a comment. So `return $ y#$_{1}$#`
//! (`escapeinside=##,mathescape`) prints a code `$` and a subscript, as arXiv's PDF (2105.01632, 19 Errors).
//! `texcomments` is listings' `texcl`; an escape runs under minted's fallback `\PYG…` macros (minted.sty:1336-1353;
//! 2602.03777); `autogobble` dedents as Python's `textwrap.dedent`, as the loaded version cuts (`minted_autogobble`).
//! Guards `perfect_kernel_batchmintedkeys::{minted_escapes_as_pygments_reads_them,
//! minted_autogobble_strips_the_common_indent, minted_autogobble_dedents_the_shown_lines}`.
//!
//! ## minted 2 and minted 3
//!
//! minted 3 (3.0.0, 2024/09/22, the latexminted rewrite) changed two things the binding draws differently: `autogobble`
//! dedents the whole body before fancyvrb cuts at `firstline`/`lastline` (latexminted command_highlight.py:353-356),
//! where minted 2 dedents the lines before the cut, the shown ones and those after apart (minted2.sty:950-954, the cut
//! read as fancyvrb reads it, a number after expansion, fancyvrb.sty:159-182); and a `\newminted` environment reads
//! `[<options>]` on its `\begin` line (minted.sty:1849-1866), where minted 2's takes no argument and fancyvrb errs on
//! the text (minted2.sty:1157-1167, fancyvrb.sty:365-376). As the zref-clever binding (BM's design, DG 2026-12-17,
//! FIDELITY_CHARTER §5), each version has its own internals, `\lx@minted@begin@vII`/`@vIII`,
//! `\lx@minted@inputminted@…` and `\lx@minted@newminted@…`, and one block at the end of the package, when
//! `\ver@minted.sty` holds the loaded file's date, makes `\begin{minted}`, `\inputminted` and `\newminted` those of
//! minted 3 (`\@ifpackagelater{minted}{2024/09/22}`) or of minted 2; the rest is shared. A paper's own copy decides
//! (12 of the 15 census papers shipping one ship minted 2, e.g. 2401.13772, 2609.21330; 2602.03777 ships 3.6.0); the
//! TeX tree's otherwise (minted 3 from TeX Live 2025). minted 1.x (to 2011/09/17) is read as minted 2 with one Info,
//! and no version steps aside: the raw minted needs shell escape, so every listing would be lost. Text after a
//! `\begin` line's arguments is fancyvrb's to scan in both, an Error naming it (`fancyvrb_read_raw_lines`). Both
//! versions' displays take the one cache path below (`minted_cached_display`). Guards
//! `perfect_kernel_batchminteddispatch::{minted_v2_autogobble_dedents_the_shown_lines,
//! minted_v3_autogobble_dedents_the_whole_body, minted_v2_firstline_macro_dedents_the_shown_lines,
//! newminted_v2_begin_line_options_err, newminted_v3_reads_options_on_its_begin_line,
//! minted_begin_line_after_an_open_escape_group_keeps_the_body}`. (OD #157)
//!
//! ## Pygments colors from a shipped cache
//!
//! When a paper ships minted's Pygments cache, `\begin{minted}`, `\inputminted` and `\mintinline` re-emit Pygments'
//! colors (green bold keywords, teal italic comments, blue names, gray operators, purple decorators, …) from the cache,
//! matched by content, not by minted's MD5 or counter keying (`minted_frozencache.rs` holds the method). The cache is
//! read in the layout it is in, whichever minted is loaded: minted 3's `<style>.style.minted` and `*.highlight.minted`,
//! minted 2's `<style>.pygstyle` and `*.pygtex` (before 2.6 under the prefix `\PYG<style>`). Its directory is the
//! `cachedir` package option, expanded (`\jobname-cache`), else minted 2's `_minted-<jobname>` or minted 3's `_minted`;
//! its style the one in force (`\usemintedstyle`, `\setminted{style=…}`, the listing's own `style`, else `default`),
//! and with no style file for it the listing keeps the listings path. The plain-code map is built once per directory.
//! Compound classes (`n+nf`, `l+m+mf`) resolve as `\PYG@toks` does: the color of the last sub-class that sets one,
//! bold and italic accumulating. A display whose cached body carries TeX that Pygments passed through unescaped (a
//! `mathescape` or `texcomments` comment's `$…$`, an `escapeinside` pair) keeps the listings path, which typesets it; a
//! lone escape character or a string `$`, which Pygments escapes, stays coloured code (2402.14485, 2403.16341). A
//! `\mintinline` under any escape key keeps it, and so does a block cut by `firstline`/`lastline`. The match drops the
//! columns each minted drops before Pygments (`Gobble`: minted 2's `gobble` filter is bypassed under `escapeinside`,
//! 1807.03757, 2109.12570) and prefers the body of the minted whose style file the cache holds (2403.16341 ships both).
//! Colored lines reuse the listings constructors
//! (`\@lst@startline{<number tags>}` … `\@lst@endline`, numbered as listings numbers them, the special-char table: `<`
//! → `\textless`, `_` → `\textunderscore`, …; `ltx_lst_space` runs, base64 `data`), through `listings_sty`'s
//! `lst_process_display_with`/`lst_process_block_with`, which take built body tokens; the re-parsing entry points
//! delegate to them, so the uncolored path is byte-identical. Reading the cache is allowed: it is the host's source
//! tree, like a `.sty`; the self-contained-binary rule bans only reading latexml-oxide's own resources from disk.
//! A `\mintinline` reads an end of line in a macro's argument as the one space TeX's argument holds (1904.02809), and a
//! snippet the cache does not hold goes to `\lstinline`, as without a cache. `\mintinline` snippets of classes `n`/`p`
//! stay uncolored (as Pygments); `\newmintinline` aliases do not take the cache path. Witnesses 2605.03143 (minted 3),
//! 2103.00587 (minted 2, `linenos`), 2210.12375 (`trac`), 1604.04591 (pre-2.6 prefix), 2602.03777
//! (`cachedir=\jobname-cache`), 2105.01632 (`mathescape`), 2409.09376 (`texcomments`). Guards
//! `06_cluster_regressions::minted_frozencache_colors_from_pygments_cache_157` (a hand-built `_minted/`, the
//! `#008000`/`#0000FF` spans, a no-cache control), `perfect_kernel_batchmintedcachev2::{
//! minted2_cache_in_its_cachedir_colours_the_listing, minted2_cache_colours_in_the_style_in_force,
//! minted2_pre_2_6_prefixed_cache_colours_the_listing, minted3_cache_in_its_cachedir_colours_in_its_style,
//! minted_cache_declines_a_listing_whose_escape_passes_tex,
//! minted_cache_colours_an_escape_character_pygments_escaped, minted_cache_key_drops_the_gobbled_columns,
//! mintinline_reads_an_argument_newline_as_a_space_and_hands_a_miss_to_lstinline}`. (OD #157)
use latexml_package::{
  package::listings_sty::{
    listings_read_raw_file, lst_class_reset, lst_group_opener_keys, lst_process_display_scoped,
    lst_process_display_with, lst_scoped,
  },
  prelude::*,
};

use crate::minted_frozencache::Gobble;

/// The listings keys every minted body starts from: minted's own defaults (minted.sty:1005 `mathescape=false`, :1013
/// `texcl=false`, :1019 `escapeinside=`), fancyvrb's and fvextra's for the keys listings shares with them (fancyvrb.sty
/// :289, :569, :607-609, :977, :1051, :1093; fvextra.sty:2763, :2792), and `lx@pygments`; fancyvrb's font,
/// `fontfamily=tt` unless a document's `\fvset` or the listing's options say otherwise (fancyvrb.sty:466-476
/// `\FV@SetupFont`, :529; `lx@minted@setupfont`). A document's `\lstset` for its `{lstlisting}`s thus leaves its minted
/// listings alone: the `$` of a shell `sed "s/$/…/"` opened math (1812.09490, a Fatal), strings printed ␣ (2105.06361,
/// 2401.13034, 2405.21060). Guards `perfect_kernel_batch77q::minted_body_ignores_the_document_listings_escapes`,
/// `perfect_kernel_batchenvtrk2::{minted_strings_show_no_visible_spaces,
/// minted_ignores_the_document_showstringspaces}`,
/// `perfect_kernel_batchmintedkeys::minted_ignores_the_document_listings_layout`. minted has no such key as the others,
/// which are listings' own defaults (listings_sty.rs's `\lstset`): a document's reached it (2605.08604's `literate` and
/// black `backgroundcolor`, 267 Errors; 2406.07944's Python strings). Every key the listings binding reads is here or in
/// [`MINTED_LST_CHARACTERS`]. Repros `listings-algorithms/minted_{starts_from_the_defaults_of_listings,keeps_its_own_look}`.
const MINTED_LST_RESET: &[(&str, &str)] = &[
  ("literate", ""),
  ("ndkeywordstyle", "keywordstyle"),
  ("identifierstyle", ""),
  ("commentstyle", "\\itshape"),
  ("stringstyle", ""),
  ("tagstyle", ""),
  ("directivestyle", "keywordstyle"),
  ("texcsstyle", "keywordstyle"),
  ("sensitive", ""),
  ("extendedchars", "false"),
  ("print", "true"),
  ("linerange", ""),
  ("firstline", "1"),
  ("lastline", "9999999"),
  ("showlines", "false"),
  ("title", ""),
  ("caption", ""),
  ("label", ""),
  ("name", ""),
  ("escapeinside", ""),
  ("escapebegin", ""),
  ("escapeend", ""),
  ("texcl", "false"),
  ("showstringspaces", "false"),
  ("showspaces", "false"),
  ("tabsize", "8"),
  ("formfeed", "\\bigbreak"),
  ("gobble", "0"),
  ("autogobble", ""),
  ("ungobble", ""),
  ("numbers", "none"),
  ("firstnumber", "auto"),
  ("stepnumber", "1"),
  ("numberfirstline", "false"),
  ("numberblanklines", "true"),
  ("breaklines", "false"),
  ("frame", "none"),
  ("framerule", "0.4pt"),
  ("framesep", "3pt"),
  ("aboveskip", "\\medskipamount"),
  ("belowskip", "\\medskipamount"),
  ("backgroundcolor", ""),
  ("rulecolor", ""),
  ("linebackgroundcolor", ""),
  ("basicstyle", "\\lx@minted@setupfont"),
  ("lx@pygments", "true"),
];

/// The class of each character (`\lst@SelectStdCharTable`, listings.sty:879-946), which these keys set between them
/// (`mathescape` and `escapechar` take theirs out of the letters): all are given back once one of them has another value.
const MINTED_LST_CHARACTERS: &[(&str, &str)] = &[
  ("mathescape", "false"),
  ("escapechar", ""),
  (
    "alsoletter",
    "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ@$\\_",
  ),
  ("alsodigit", "0123456789"),
  ("alsoother", "!\"#\\%&'()*+,-./:;<=>?[\\\\]^\\{|\\}~"),
];

/// The part of the reset that changes anything here, as a key list: a key that has its default is left out, so a document
/// without an `\lstset` pays for none. `language={}` always: it drops the words and delimiters any other key added; so the
/// first keywords' style, which a `keywordstyle` under `classoffset=1` leaves as it was.
fn minted_lst_reset() -> String {
  let holds = |(key, default): &(&str, &str)| {
    with_value(&s!("LST@{key}"), |value| {
      value.map_or(default.is_empty(), |value| value.eq_text(default))
    })
  };
  let characters = match MINTED_LST_CHARACTERS.iter().all(holds) {
    true => &[],
    false => MINTED_LST_CHARACTERS,
  };
  let mut reset = s!(
    "language={{}},classoffset=0,keywordstyle={{\\bfseries}}{}",
    lst_class_reset()
  );
  for (key, default) in characters
    .iter()
    .chain(MINTED_LST_RESET.iter().filter(|key| !holds(key)))
  {
    reset.push_str(&s!(",{key}={{{default}}}"));
  }
  reset
}

/// What a minted key does to the listings substrate. minted's keys are its own (minted.sty v3 :906-1037, minted2.sty
/// v2.9 :638-731, the union of minted 2, to 2023/12/18, and minted 3, from 2024/09/22); each is either a listings key of the same name
/// and output, mapped to the listings key that draws the same thing, or recorded and dropped, as a Pygments or layout
/// option listings cannot show.
#[derive(Clone, Copy)]
enum MintedKey {
  /// A listings key of the same name that prints the same listing.
  Same,
  /// fvextra's `linenos` (fvextra.sty:2156): `numbers=left`, `=false` `numbers=none`.
  Linenos,
  /// Pygments' `texcomments` (minted2.sty:652, the same switch as `texcl`): listings' `texcl`.
  Texcl,
  /// `escapeinside`, `mathescape`: listings' keys, read as Pygments reads them under `lx@pygments`.
  Escape,
  /// A colour by name or by command (fvextra.sty:2435-2444 `backgroundcolor`, `bgcolor`; `rulecolor`, `fillcolor`):
  /// the listings key, which takes the command (`backgroundcolor=\color{…}`).
  Color(&'static str),
  /// `stepnumber`: fancyvrb numbers the lines whose number is a multiple (fancyvrb.sty:1049), listings every n-th
  /// from the first (`\lst@SkipOrPrintLabel`), which is fvextra's `stepnumberfromfirst`; mapped only with it.
  StepNumber,
  /// fvextra's `stepnumberfromfirst`, read with `stepnumber`.
  StepFromFirst,
  /// fancyvrb's font keys (fancyvrb.sty:478-510, fvextra.sty:2240-2248 `fontencoding`): set with `\fvset` in the
  /// listing's `basicstyle`, before `\lx@minted@setupfont` reads them.
  Font,
  /// fvextra's `curlyquotes` (fvextra.sty:2228-2239): listings' `upquote`, its negation.
  CurlyQuotes,
  /// `gobble`, `gobblefilter`: listings' `gobble`, by the loaded minted (`gobble_columns`).
  Gobble,
  /// Recorded and dropped.
  Ignored,
}

/// The listings keys of the same name and output (fancyvrb.sty, fvextra.sty; lstdoc §4.3-4.14).
const MINTED_SAME_KEYS: &[&str] = &[
  "breakautoindent",
  "breakindent",
  "breaklines",
  "firstline",
  "firstnumber",
  "frame",
  "framerule",
  "framesep",
  "lastline",
  "numberfirstline",
  "numbers",
  "numbersep",
  "resetmargins",
  "showspaces",
  "showtabs",
  "tab",
  "tabsize",
  "xleftmargin",
  "xrightmargin",
];

/// minted's other keys (both versions), which listings has no way to show or shows otherwise: `label` is fancyvrb's
/// frame title, not a `\label`; `style` the Pygments style, not an `\lstdefinestyle`; `numberblanklines=false` leaves a
/// blank line uncounted in fancyvrb (fancyvrb.sty:1028-1038) but counted in listings.
const MINTED_IGNORED_KEYS: &[&str] = &[
  "autogobble",
  "backgroundcolorvphantom",
  "baselinestretch",
  "beameroverlays",
  "bgcolorpadding",
  "bgcolorvphantom",
  "breakafter",
  "breakafterinrun",
  "breakaftersymbolpost",
  "breakaftersymbolpre",
  "breakanywhere",
  "breakanywhereinlinestretch",
  "breakanywheresymbolpost",
  "breakanywheresymbolpre",
  "breakbefore",
  "breakbeforeinrun",
  "breakbeforesymbolpost",
  "breakbeforesymbolpre",
  "breakbytoken",
  "breakbytokenanywhere",
  "breakindentnchars",
  "breaksymbol",
  "breaksymbolindent",
  "breaksymbolindentleft",
  "breaksymbolindentleftnchars",
  "breaksymbolindentnchars",
  "breaksymbolindentright",
  "breaksymbolindentrightnchars",
  "breaksymbolleft",
  "breaksymbolright",
  "breaksymbolsep",
  "breaksymbolsepleft",
  "breaksymbolsepleftnchars",
  "breaksymbolsepnchars",
  "breaksymbolsepright",
  "breaksymbolseprightnchars",
  "codetagify",
  "encoding",
  "envname",
  "extrakeywords",
  "extrakeywordsconstant",
  "extrakeywordsdeclaration",
  "extrakeywordsnamespace",
  "extrakeywordspseudo",
  "extrakeywordsreserved",
  "extrakeywordstype",
  "formatcom",
  "funcnamehighlighting",
  "highlightcolor",
  "highlightlines",
  "ignorelexererrors",
  "keywordcase",
  "label",
  "labelposition",
  "listparameters",
  "literalenvname",
  "literatecomment",
  "numberblanklines",
  "obeytabs",
  "outencoding",
  "python3",
  "rangeregex",
  "rangeregexdotall",
  "rangeregexmatchnumber",
  "rangeregexmultiline",
  "rangestartafterstring",
  "rangestartstring",
  "rangestopbeforestring",
  "rangestopstring",
  "reflabel",
  "samepage",
  "space",
  "spacecolor",
  "startinline",
  "stepnumberoffsetvalues",
  "stripall",
  "stripnl",
  "style",
  "tabcolor",
  "tokenmerge",
  "vspace",
];

/// The meaning of minted key `key`; `None` for a key minted does not declare. Guard
/// `perfect_kernel_batchmintedkeys::minted_own_keys_number_and_color_the_listing`.
fn minted_key(key: &str) -> Option<MintedKey> {
  Some(match key {
    "linenos" => MintedKey::Linenos,
    "texcomments" | "texcl" => MintedKey::Texcl,
    "escapeinside" | "mathescape" => MintedKey::Escape,
    "bgcolor" | "backgroundcolor" => MintedKey::Color("backgroundcolor"),
    "rulecolor" => MintedKey::Color("rulecolor"),
    "fillcolor" => MintedKey::Color("fillcolor"),
    "stepnumber" => MintedKey::StepNumber,
    "stepnumberfromfirst" => MintedKey::StepFromFirst,
    "fontencoding" | "fontfamily" | "fontseries" | "fontshape" | "fontsize" => MintedKey::Font,
    "curlyquotes" => MintedKey::CurlyQuotes,
    "gobble" | "gobblefilter" => MintedKey::Gobble,
    _ if MINTED_SAME_KEYS.contains(&key) => MintedKey::Same,
    _ if MINTED_IGNORED_KEYS.contains(&key) => MintedKey::Ignored,
    _ => return None,
  })
}

/// The items of a key list split at its top-level commas, each with its key and its value (`None` when bare), as
/// keyval.sty splits them; the item's own tokens are kept for a key passed on as written.
fn minted_key_items(opts: &Tokens) -> Vec<(String, Option<Tokens>, Vec<Token>)> {
  let mut items = Vec::new();
  let mut item: Vec<Token> = Vec::new();
  let mut depth = 0usize;
  let toks = opts.unlist_ref();
  for (i, t) in toks.iter().enumerate() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ => {},
    }
    let comma = depth == 0 && *t == T_OTHER!(",");
    if !comma {
      item.push(*t);
    }
    if comma || i + 1 == toks.len() {
      let taken = std::mem::take(&mut item);
      let mut d = 0usize;
      let eq = taken.iter().position(|t| {
        match t.get_catcode() {
          Catcode::BEGIN => d += 1,
          Catcode::END => d = d.saturating_sub(1),
          _ => {},
        }
        d == 0 && *t == T_OTHER!("=")
      });
      let (key, value) = match eq {
        Some(at) => (
          Tokens::new(taken[..at].to_vec()).to_string(),
          Some(Tokens::new(taken[at + 1..].to_vec()).strip_braces()),
        ),
        None => (Tokens::new(taken.clone()).to_string(), None),
      };
      let key = key.trim().to_string();
      if !key.is_empty() {
        items.push((key, value, taken));
      }
    }
  }
  items
}

/// A colour key's listings value: a colour name in `\color{…}`, a command as given; none for `none` or empty.
fn minted_color_command(value: &Tokens) -> Option<Vec<Token>> {
  let toks = value.unlist_ref();
  let name = value.to_string();
  let name = name.trim();
  if name.is_empty() || name == "none" {
    None
  } else if toks
    .iter()
    .find(|t| t.get_catcode() != Catcode::SPACE)
    .is_some_and(|t| t.get_catcode() == Catcode::CS)
  {
    Some(toks.to_vec())
  } else {
    let mut out = vec![T_CS!("\\color"), T_BEGIN!()];
    out.extend(toks.iter().cloned());
    out.push(T_END!());
    Some(out)
  }
}

/// The font keys of a minted key list, in order, and its last `curlyquotes` as listings' `upquote`.
fn minted_font_keys(items: &[(String, Option<Tokens>, Vec<Token>)]) -> (Vec<Token>, Option<bool>) {
  let mut font: Vec<Token> = Vec::new();
  let mut upquote = None;
  for (key, value, item) in items {
    match minted_key(key) {
      Some(MintedKey::Font) => {
        if !font.is_empty() {
          font.push(T_OTHER!(","));
        }
        font.extend(item.iter().cloned());
      },
      Some(MintedKey::CurlyQuotes) => {
        upquote = Some(
          value
            .as_ref()
            .is_some_and(|v| v.to_string().trim() == "false"),
        );
      },
      _ => {},
    }
  }
  (font, upquote)
}

/// A minted listing's font: its font keys set with `\fvset`, then `\lx@minted@setupfont`.
fn minted_font_style(font: Vec<Token>) -> Vec<Token> {
  let mut style = Vec::new();
  if !font.is_empty() {
    style.extend([T_CS!("\\fvset"), T_BEGIN!()]);
    style.extend(font);
    style.push(T_END!());
  }
  style.push(T_CS!("\\lx@minted@setupfont"));
  style
}

/// fvextra's quotes (fvextra.sty:2228-2239 `curlyquotes=false`, upquote.sty) unless a document's `\fvset` curls them.
fn minted_default_upquote() -> bool { !x_equals(&T_CS!("\\ifFV@CurlyQuotes"), &T_CS!("\\iftrue")) }

/// A minted listing that may take the cache path (`minted_frozencache.rs`): its font tokens, `upquote`, Pygments style
/// (the last `style` key, `default` without one: minted.sty:1037, minted2.sty:839), whether an escape key may pass TeX
/// into Pygments' output (`texcomments`, `mathescape`, a non-empty `escapeinside`), and the columns each minted drops
/// before Pygments lexes the code.
struct CacheListing {
  font:    Vec<Token>,
  upquote: bool,
  style:   String,
  escapes: bool,
  /// The delimiters of a non-empty `escapeinside`.
  pair:    Option<(char, char)>,
  gobble:  Gobble,
}

/// The cache-path reading of a minted listing that does not run through listings' keys (minted2.sty:640, :648,
/// :651-653 `-P escapeinside`, `-F gobble:n`, `-P texcomments`, `-P mathescape`; minted.sty:1001-1019, :1181); `None`
/// when a `gobble` is no count, so its key is unknown.
fn minted_cache_style(
  lang: Option<&Tokens>,
  inline: bool,
  own: &[Option<&Tokens>],
) -> Option<CacheListing> {
  let items = minted_key_items(&minted_options(lang, inline, own));
  let (font, upquote) = minted_font_keys(&items);
  let mut style = s!("default");
  let (mut texcl, mut mathescape, mut escapeinside) = (false, false, String::new());
  let (mut gobble, mut gobblefilter) = (Some(0), Some(0));
  for (key, value, _) in &items {
    let value = value.as_ref().map(|v| v.to_string().trim().to_string());
    let switch = || value.as_deref().is_none_or(|v| v != "false");
    match key.as_str() {
      "style" => match value.as_deref() {
        Some(name) if !name.is_empty() => style = name.to_string(),
        _ => style = s!("default"),
      },
      "texcl" | "texcomments" => texcl = switch(),
      "mathescape" => mathescape = switch(),
      "escapeinside" => escapeinside = value.clone().unwrap_or_default(),
      "gobble" => gobble = value.as_deref().and_then(|v| v.parse().ok()),
      "gobblefilter" => gobblefilter = value.as_deref().and_then(|v| v.parse().ok()),
      _ => {},
    }
  }
  let pair = match escapeinside.chars().collect::<Vec<_>>()[..] {
    [left, right] => Some((left, right)),
    _ => None,
  };
  Some(CacheListing {
    font: minted_font_style(font),
    upquote: upquote.unwrap_or_else(minted_default_upquote),
    style,
    escapes: texcl || mathescape || !escapeinside.is_empty(),
    pair,
    gobble: gobble_columns(gobble?, gobblefilter?, pair.is_some()),
  })
}

/// The columns each minted drops for `gobble` and minted 3's `gobblefilter` ([`Gobble`]): Pygments' filters are
/// bypassed under an `escapeinside` pair, latexminted's own `gobble` is not.
fn gobble_columns(gobble: usize, gobblefilter: usize, escape_pair: bool) -> Gobble {
  let filtered = |columns: usize| if escape_pair { 0 } else { columns };
  Gobble {
    minted2: filtered(gobble),
    minted3: gobble + filtered(gobblefilter),
  }
}

/// The cache-path body of a minted display listing of `text`: its font, then Pygments' coloured lines; `None`, the
/// listings path, when the cache does not hold it or holds it with TeX Pygments passed through (an escape key's
/// work, typeset there; a lone escape character or a string `$` Pygments escaped stays code: 2402.14485,
/// 2403.16341).
fn minted_cached_display(listing: &CacheListing, text: &str) -> Option<Vec<Token>> {
  let body = crate::minted_frozencache::colored_display_body(
    text,
    &listing.style,
    listing.upquote,
    listing.gobble,
  )?;
  Some([listing.font.clone(), body].concat())
}

/// The tokens of a minted display of `text` whose `keys` are in force: the cache's coloured lines, or the listings path. There
/// a cache that holds the body, its TeX passed through, in one minted's layout alone tells which minted cut it: that one's
/// `gobble` joins the `keys` (2106.02623: minted 2 cut nothing under `escapeinside=||,gobble=2`, minted 3 cuts inside `|`).
fn minted_display(
  lang: Option<&Tokens>,
  own: &[Option<&Tokens>],
  text: &str,
  keys: &mut Vec<Token>,
) -> Result<Vec<Token>> {
  if let Some(listing) = minted_cache_style(lang, false, own) {
    if let Some(body) = minted_cached_display(&listing, text) {
      return Ok(lst_scoped(lst_process_display_with(None, text, body)));
    }
    if let Some(pair) = listing.pair
      && let Some(columns) =
        crate::minted_frozencache::cached_gobble(text, &listing.style, listing.gobble, pair)
    {
      let gobble = ExplodeText!(s!("gobble={columns}"));
      let mut reset = vec![T_CS!("\\lstset"), T_BEGIN!()];
      reset.extend(gobble.iter().cloned());
      reset.push(T_END!());
      digest(Tokens::new(reset))?;
      keys.push(T_OTHER!(","));
      keys.extend(gobble);
    }
  }
  Ok(lst_process_display_scoped(None, text))
}

/// minted's options turned into listings keys: each key by its [`MintedKey`]; a key minted does not declare passes on
/// as written, for listings to know or warn about. `display`: drawn as a display; an inline listing draws no background.
fn minted_options_as_listings(opts: &Tokens, display: bool) -> Vec<Token> {
  let mut out: Vec<Token> = Vec::new();
  let push = |out: &mut Vec<Token>, item: Vec<Token>| {
    if !out.is_empty() {
      out.push(T_OTHER!(","));
    }
    out.extend(item);
  };
  let mut step: Option<Tokens> = None;
  let mut from_first = false;
  let mut colors: Vec<(&'static str, Option<Vec<Token>>)> = Vec::new();
  let is_false = |value: &Option<Tokens>| {
    value
      .as_ref()
      .is_some_and(|v| v.to_string().trim() == "false")
  };
  let items = minted_key_items(opts);
  let (font, upquote) = minted_font_keys(&items);
  for (key, value, item) in items {
    match minted_key(&key) {
      None | Some(MintedKey::Same | MintedKey::Escape) => push(&mut out, item),
      Some(MintedKey::Linenos) => {
        let numbers = if is_false(&value) {
          "numbers=none"
        } else {
          "numbers=left"
        };
        push(&mut out, Tokenize!(numbers).unlist());
      },
      Some(MintedKey::Texcl) => {
        let mut texcl = Tokenize!("texcl").unlist();
        if let Some(value) = value {
          texcl.push(T_OTHER!("="));
          texcl.extend(value.unlist());
        }
        push(&mut out, texcl);
      },
      // A colour is the last one given (`bgcolor=none` drops a `\setminted` one): listings' background is set once.
      Some(MintedKey::Color(lst_key)) => {
        colors.retain(|(k, _)| *k != lst_key);
        colors.push((lst_key, value.as_ref().and_then(minted_color_command)));
      },
      Some(MintedKey::StepNumber) => step = value,
      Some(MintedKey::StepFromFirst) => from_first = !is_false(&value),
      Some(MintedKey::Font | MintedKey::CurlyQuotes | MintedKey::Gobble | MintedKey::Ignored) => {},
    }
  }
  if !font.is_empty() {
    let mut basicstyle = Tokenize!("basicstyle=").unlist();
    basicstyle.push(T_BEGIN!());
    basicstyle.extend(minted_font_style(font));
    basicstyle.push(T_END!());
    push(&mut out, basicstyle);
  }
  if let Some(upquote) = upquote {
    push(
      &mut out,
      Tokenize!(if upquote {
        "upquote=true"
      } else {
        "upquote=false"
      })
      .unlist(),
    );
  }
  for (lst_key, command) in colors {
    if let Some(command) = command.filter(|_| display || lst_key != "backgroundcolor") {
      let mut color: Vec<Token> = ExplodeText!(s!("{lst_key}=")).into_iter().collect();
      color.push(T_BEGIN!());
      color.extend(command);
      color.push(T_END!());
      push(&mut out, color);
    }
  }
  if from_first && let Some(step) = step {
    let mut stepnumber = Tokenize!("stepnumber=").unlist();
    stepnumber.extend(step.unlist());
    push(&mut out, stepnumber);
  }
  out
}

/// The options a minted command runs under, in minted's order, the later winning (minted2.sty:603-637
/// `\minted@get@opt`; minted.sty:1633-1646 `\setminted`, `\setmintedinline`): `\setminted`'s, its language's, for an
/// inline command `\setmintedinline`'s and its language's, then the definer's and the command's own.
fn minted_options(lang: Option<&Tokens>, inline: bool, own: &[Option<&Tokens>]) -> Tokens {
  let lang = lang
    .map(|l| l.to_string().trim().to_string())
    .unwrap_or_default();
  let mut scopes = vec![s!("MINTED_OPTS@g"), s!("MINTED_OPTS@lang:{lang}")];
  if inline {
    scopes.push(s!("MINTED_OPTS@g@i"));
    scopes.push(s!("MINTED_OPTS@lang:{lang}@i"));
  }
  let mut opts: Vec<Token> = Vec::new();
  let stored = scopes.iter().filter_map(|scope| match lookup_value(scope) {
    Some(Stored::Tokens(toks)) => Some(toks),
    _ => None,
  });
  for list in stored.chain(own.iter().flatten().map(|t| (*t).clone())) {
    if list.unlist_ref().is_empty() {
      continue;
    }
    if !opts.is_empty() {
      opts.push(T_OTHER!(","));
    }
    opts.extend(list.unlist());
  }
  Tokens::new(opts)
}

/// The listings keys a minted listing runs under: `<minted_lst_reset>,language=<lang>,<its options as listings keys>`;
/// `inline`: `\setmintedinline`'s scopes apply; `display`: the minted whose display it is.
fn minted_lst_keys(
  lang: Option<&Tokens>,
  inline: bool,
  display: Option<MintedVersion>,
  own: &[Option<&Tokens>],
) -> Vec<Token> {
  let mut kv: Vec<Token> =
    mouth::tokenize_internal(TeXString::assembled(minted_lst_reset())).unlist();
  kv.extend(
    Tokenize!(if minted_default_upquote() {
      ",upquote=true"
    } else {
      ",upquote=false"
    })
    .unlist(),
  );
  if let Some(lang) = lang.filter(|l| !l.unlist_ref().is_empty()) {
    kv.extend(Tokenize!(",language=").unlist());
    kv.extend(lang.unlist_ref().iter().cloned());
  }
  let opts = minted_options_as_listings(&minted_options(lang, inline, own), display.is_some());
  if !opts.is_empty() {
    kv.push(T_OTHER!(","));
    kv.extend(opts);
  }
  if let Some(version) = display
    && let Some(listing) = minted_cache_style(lang, inline, own)
  {
    let columns = match version {
      MintedVersion::V2 => listing.gobble.minted2,
      MintedVersion::V3 => listing.gobble.minted3,
    };
    kv.extend(ExplodeText!(s!(",gobble={columns}")));
  }
  kv
}

/// The minted version whose behaviour a `\lx@minted@…@v<version>` internal follows; the dispatch at the end of the
/// package makes the public names those of the loaded version (OXIDIZED_DESIGN_DIVERGENCES #157).
#[derive(Clone, Copy)]
enum MintedVersion {
  /// minted 2.0 to 2.9 (2013/07/30 to 2023/12/18; minted2.sty), and minted 1.x read as 2.
  V2,
  /// minted 3 (2024/09/22 on; minted.sty): the latexminted rewrite.
  V3,
}

/// A display's code under `autogobble` (the last one given): Python's `textwrap.dedent`, which minted runs on it
/// before Pygments (latexminted command_highlight.py:353-354; minted2.sty:920 `\minted@autogobble`). minted 2 dedents
/// the lines before `firstline`, the shown ones and those after `lastline` apart (minted2.sty:950-954), so the shown
/// lines lose their own common indent; minted 3 dedents the whole body and fancyvrb cuts after (latexminted
/// command_highlight.py:353-356; `VerbatimBuffer` resets the cut, fvextra.sty:1639-1643).
fn minted_autogobble(
  text: String,
  lang: Option<&Tokens>,
  own: &[Option<&Tokens>],
  version: MintedVersion,
) -> Result<String> {
  let items = minted_key_items(&minted_options(lang, false, own));
  let last = |name: &str| items.iter().rfind(|(key, ..)| key == name);
  let on = last("autogobble").is_some_and(|(_, value, _)| {
    value
      .as_ref()
      .is_none_or(|v| v.to_string().trim() != "false")
  });
  if !on {
    return Ok(text);
  }
  let lines: Vec<&str> = text.split('\n').collect();
  if let MintedVersion::V3 = version {
    return Ok(textwrap_dedent(&lines).join("\n"));
  }
  // fancyvrb's `\FancyVerbStartNum`/`\FancyVerbStopNum`, 0 when unset: `s = max(0, start-1)`, `e = max(s, stop)` or
  // the end (minted2.sty:950-951).
  let number = |name: &str| -> Result<usize> {
    Ok(match last(name).and_then(|(_, value, _)| value.as_ref()) {
      Some(value) => fancyvrb_line_number(value)?,
      None => 0,
    })
  };
  let start = number("firstline")?.saturating_sub(1).min(lines.len());
  let stop = number("lastline")?;
  let end = if stop > 0 {
    stop.max(start).min(lines.len())
  } else {
    lines.len()
  };
  Ok(
    [&lines[..start], &lines[start..end], &lines[end..]]
      .into_iter()
      .flat_map(textwrap_dedent)
      .collect::<Vec<_>>()
      .join("\n"),
  )
}

/// A `firstline`/`lastline` value as fancyvrb reads it (fancyvrb.sty:159-182): `\@tempcnta=0<value>\relax`, so the
/// value expanded (`firstline=\fl`) is a number only when digits and at most one space make all of it; anything else
/// is fancyvrb's start or stop string, which leaves the number unset (0 here).
fn fancyvrb_line_number(value: &Tokens) -> Result<usize> {
  let text = Expand!(value.clone()).to_string();
  let text = text.trim();
  let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
  let rest = &text[digits..];
  Ok(if rest.strip_prefix(' ').unwrap_or(rest).is_empty() {
    text[..digits].parse().unwrap_or(0)
  } else {
    0
  })
}

/// Python's `textwrap.dedent` on lines: the longest indent every non-blank line starts with removed, a line of blanks
/// emptied.
fn textwrap_dedent<'a>(lines: &[&'a str]) -> Vec<&'a str> {
  let blank = |line: &str| line.chars().all(|c| c == ' ' || c == '\t');
  let mut margin: Option<&str> = None;
  for line in lines.iter().filter(|line| !blank(line)) {
    let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    margin = Some(match margin {
      None => indent,
      Some(m) => {
        let common = m
          .bytes()
          .zip(indent.bytes())
          .take_while(|(a, b)| a == b)
          .count();
        &m[..common]
      },
    });
  }
  let margin = margin.unwrap_or_default().len();
  lines
    .iter()
    .map(|line| if blank(line) { "" } else { &line[margin..] })
    .collect()
}

/// `\setminted[<lang>]{<opts>}` (`inline`: `\setmintedinline`): the options added to the scope's, in the current group.
fn minted_set_options(lang: Option<&Tokens>, opts: &Tokens, inline: bool) {
  let lang = lang
    .map(|l| l.to_string().trim().to_string())
    .unwrap_or_default();
  let mut scope = if lang.is_empty() {
    s!("MINTED_OPTS@g")
  } else {
    s!("MINTED_OPTS@lang:{lang}")
  };
  if inline {
    scope.push_str("@i");
  }
  let mut list = match lookup_value(&scope) {
    Some(Stored::Tokens(toks)) => toks.unlist(),
    _ => Vec::new(),
  };
  if !list.is_empty() {
    list.push(T_OTHER!(","));
  }
  list.extend(opts.unlist_ref().iter().cloned());
  assign_value(&scope, Stored::Tokens(Tokens::new(list)), None);
}

/// `\lstinline[<the listings keys>]`, the inline listing a `\mint`/`\mintinline` stands in for.
fn minted_lstinline(lang: &Tokens, inline: bool, own: &[Option<&Tokens>]) -> Tokens {
  let mut out = vec![T_CS!("\\lstinline"), T_OTHER!("[")];
  out.extend(minted_lst_keys(Some(lang), inline, None, own));
  out.push(T_OTHER!("]"));
  Tokens::new(out)
}

LoadDefinitions!({
  // minted.sty:282 reads its options with `\ProcessPgfOptions`, which marks them processed: `\@curroptions` stays as it was.
  key_options_processed()?;
  RequirePackage!("ifplatform");
  RequirePackage!("xcolor");
  RequirePackage!("lineno");
  RequirePackage!("framed");
  // minted.sty:155-165 `chapter`/`section` (the listing counter's `within`) and `newfloat`, read with
  // `\ProcessPgfOptions` (:282), the last one given winning; :284 `newfloat` or `float` for the `listing` float type.
  let (minted_newfloat, minted_within) = minted_float_options();
  if minted_newfloat {
    RequirePackage!("newfloat");
  } else {
    RequirePackage!("float");
  }
  RequirePackage!("calc");
  RequirePackage!("kvoptions");
  RequirePackage!("etoolbox");
  RequirePackage!("fancyvrb");
  // minted.sty:32 `\RequirePackage{fvextra}` (minted 2.2+ too): `Verbatim`'s `breaklines`/`breakanywhere` keys
  // are fvextra's; with fancyvrb alone they were undefined keys (2512.12360; Perl's ar5iv-bindings
  // minted.sty.ltxml:24 has the line commented out, KNOWN_PERL_ERRORS #916). Guard:
  // `perfect_kernel_batch70a::minted_loads_fvextra`.
  RequirePackage!("fvextra");
  // A minted listing's font: fancyvrb's `\FV@SetupFont` (fancyvrb.sty:466-476, fvextra.sty:2246) without
  // `\FV@BaseLineStretch` and `\@noligs`, which act on TeX's reading of the code; listings reads it here. A
  // document's own older fvextra may lack `\FV@FontEncoding` (1807.03757 ships v1.2).
  RawTeX!(
    r"\def\lx@minted@setupfont{\csname FV@FontEncoding\endcsname\FV@FontSize\FV@FontFamily\FV@FontSeries\FV@FontShape\selectfont}"
  );
  // Stub as listing for now
  RequirePackage!("listings");
  DeclareOption!("chapter", "");
  // minted reads its options as keys; the handler is not left defined for a later package's `chapter` option.
  let_i(&T_CS!("\\ds@chapter"), &T_RELAX!(), None);
  // csquotes' active `"` prints itself on a line fancyvrb sets (csquotes.sty:2451-2452 adds `\@verbatimquotes` to
  // `\FV@CatCodes`), so in an escape of minted's code too; the key is set in every minted listing's group (2303.07142).
  DefMacro!(
    "\\lst@@lx@pygments Until:\\end",
    r"\ifdefined\@verbatimquotes\@verbatimquotes\fi"
  );
  // INCOMPLETE IMPLEMENTATION — mostly stubs that allow content-preservation
  def_macro_noop("\\DeleteFile[]{}")?;
  DefMacro!("\\MintedPygmentize", "pygmentize");
  def_macro_noop("\\ProvideDirectory{}")?;
  def_macro_noop("\\TestAppExists{}")?;
  DefConditional!("\\ifAppExists");

  // minted.sty L273: the cache/output directory, empty by default. Poked
  // by tcolorbox's minted listing engine and by docs configuring caches
  // (sweep-11 cluster: 18 doc-corpus manuals, witness csvsimple/csvsimple).
  DefMacro!("\\minted@outputdir", "");

  // `\minted@def@optcl[default]{name}{cmdline}{value}` — minted's
  // internal option-class registry (TL minted.sty L260+). Used by
  // tcolorbox's tcbminted.code.tex to register tcb's minted-options
  // — drives the cascade for arXiv:2602.00513 (paper using
  // `\usepackage{tcolorbox}` with the `minted` library).
  // No-op stub: tcolorbox just calls these to register options that
  // would otherwise be picked up by our \mint/\inputminted stubs.
  def_macro_noop("\\minted@def@optcl[]{}{}{}")?;
  def_macro_noop("\\minted@def@optcl@e[]{}{}{}")?;
  def_macro_noop("\\minted@def@optcl@switch{}{}")?;
  // \inputminted[opts]{language}{filename} — Perl L43-53 reads the
  // referenced file via FindFile + Mouth->readRawLine, then wraps the
  // contents in \begin{minted}{language}...\end{minted}, relying on
  // mintedEnvBody to read those tokens via `gullet->readUntil(T_CS('\end'))`.
  //
  // We can't go through \begin{lstlisting} the same way: lstlisting's
  // body reader is `listings_read_raw_lines("lstlisting")` which reads
  // RAW LINES FROM THE MOUTH (the underlying TeX source), not from
  // tokens we've pushed back into the gullet. Routing \inputminted
  // through `\begin{lstlisting} ... \end{lstlisting}` therefore
  // discards the file content and instead consumes lines from the
  // surrounding `.tex` file until it hits `\end{lstlisting}` —
  // which never appears, so it eats the rest of the document.
  // Driver: 1903.09408 (\inputminted inside \begin{listing} broke
  // section nesting because \end{listing} got swallowed too).
  //
  // Solution: bypass \begin{lstlisting} entirely and call
  // lst_process_display directly with the file contents, mirroring
  // what `\begin{lstlisting}` does internally but with our string in
  // place of the read_raw_lines call.
  // `\inputminted` of each version (`minted_inputminted`), made the public name by the dispatch below.
  DefMacro!("\\lx@minted@inputminted@vII[]{}{}", sub[(opts, lang, file_arg)] {
    minted_inputminted(opts, lang, file_arg, MintedVersion::V2)
  });
  DefMacro!("\\lx@minted@inputminted@vIII[]{}{}", sub[(opts, lang, file_arg)] {
    minted_inputminted(opts, lang, file_arg, MintedVersion::V3)
  });
  def_macro_noop("\\listoflistings")?;
  DefMacro!("\\listingscaption", "Listing");
  DefMacro!("\\listoflistingscaption", "List of Listings");
  // Perl minted.sty.ltxml L58-99 dynamically defined new CSes via runtime
  // DefMacroI closures. The TeX-level equivalent uses `\expandafter\def
  // \csname <name>\endcsname` so the same user input now binds working aliases.
  //
  // Each of `\newmint` / `\newmintinline` / `\newminted` / `\newmintedfile` takes
  // an OPTIONAL `[name]` before the two mandatory `{language}{options}` args (real
  // minted.sty: `\newcommand{..}[3][]`, each with its own default name). The prior
  // port declared the first three as two-mandatory `#1#2`, so
  // `\newminted[leancode]{lean4}{...}` bound `#1 = "["` and then ran
  // `\expandafter\def\csname [\endcsname{...}` — but `\csname [\endcsname` IS the
  // control sequence `\[`, silently redefining display-math open to
  // `\begin{lstlisting}`; every later `\[` opened a listing that ran to EOF,
  // swallowing the body and `\bibliography` with no `Error:` (arXiv:2606.05629,
  // issue #520). Each of the three now branches on `\@ifnextchar[` (as
  // `\newmintedfile` already did) and consumes all three args, so the optional
  // env/command name binds correctly and nothing (least of all `\[`) leaks. Default names match
  // minted: `\newmint{lang}` → `\lang`; `\newmintinline{lang}` → `\langinline`;
  // `\newminted{lang}` → env `langcode`; the optional form uses the given name
  // verbatim.
  //
  // The inline commands (`\mint`, `\mintinline`, and the `\newmint`/`\newmintinline`
  // aliases) route to `\lstinline[language=<lang>]`, NOT `\verb`: `\verb` is
  // delimiter-based, so the common `\mintinline{lang}{code}` BRACE form read `{` as
  // the delimiter and ran past the closing `}` (garbled code + unbalanced-group
  // errors that broke following content); `\lstinline` accepts braces and, given the
  // language, highlights the snippet. Language matching is case-insensitive and an unknown
  // language (e.g. `lean4`) is a silent no-op, so minted's Pygments lexer name passes
  // through verbatim and degrades to plain text rather than erroring. `\newmintedfile[name]{lang}{opts}` defines
  // `\name[opts]{file}` (default `\<lang>file`) as `\inputminted[<opts>,<its own>]{lang}{file}` (minted.sty:1897-1909;
  // the former `\let` of the name to `\inputminted` took `[name]` for a control sequence and dropped the language).
  //
  // A `\newminted` environment is minted's own, of each version. minted 2's (minted2.sty:1157-1167) takes no argument:
  // `[…]` on its `\begin` line is text fancyvrb discards with an Error (`\lx@minted@nmd@def@vII`). minted 3's
  // (minted.sty:1849-1866): `\VerbatimEnvironment`, an optional argument on
  // the `\begin` line only (fvextra's `\FVExtraReadOArgBeforeVEnv`, so a first code line opening with `[` is code), then
  // `\begin{minted}[<\newminted options>,<its own>]{lang}` and its active end of line; the `*` form takes its options
  // as an argument. `\begin{minted}` reads to `\end{\FV@EnvironName}`, so a wrapper declaring `\VerbatimEnvironment`
  // names the end (fancyvrb.sty:295-297); `\lstnewenvironment`, used before, read to its own `\end{cppcode}` and ran
  // to the end of the file (2104.01661). Guards `perfect_kernel_batchenvtrk2::{newminted_wrapper_names_the_end,
  // newminted_reads_options_on_its_begin_line}`, `minted_newminted_optional_env_name`.
  //
  // A `\newmint`/`\newmintinline` command reads an optional `[<opts>]` before its code with fvextra's
  // `\FVExtraReadOArgBeforeVArg`, as minted.sty:1867-1886 does, and runs under `<the definer's options>,<its own>`; an
  // empty `[name]` is the default name. Read as the delimiter, `\python[escapeinside=!!]|x = 1|` ran to the end of the
  // file; an unclosed `[` ends at the paragraph, "Paragraph ended before \FV@ReadOArgContinue was complete". Guards
  // `perfect_kernel_batchmintedkeys::{newmint_command_reads_its_options, newmint_unclosed_options_end_at_the_paragraph}`.
  RawTeX!(
    r#"\def\newmint{\@ifnextchar[\lx@minted@nm@opt\lx@minted@nm@noopt}
\def\lx@minted@nm@noopt#1#2{\lx@minted@nm@def{#1}{#1}{#2}}
\def\lx@minted@nm@opt[#1]#2#3{\ifstrempty{#1}{\lx@minted@nm@def{#2}}{\lx@minted@nm@def{#1}}{#2}{#3}}
\def\lx@minted@nm@def#1#2#3{\expandafter\def\csname #1\endcsname{\FVExtraReadOArgBeforeVArg{\lx@minted@mint{#2}{#3}}}}
\def\newmintinline{\@ifnextchar[\lx@minted@nmi@opt\lx@minted@nmi@noopt}
\def\lx@minted@nmi@noopt#1#2{\lx@minted@nmi@def{#1inline}{#1}{#2}}
\def\lx@minted@nmi@opt[#1]#2#3{\ifstrempty{#1}{\lx@minted@nmi@def{#2inline}}{\lx@minted@nmi@def{#1}}{#2}{#3}}
\def\lx@minted@nmi@def#1#2#3{\expandafter\def\csname #1\endcsname{\FVExtraReadOArgBeforeVArg{\lx@minted@mintinline{#2}{#3}}}}
\def\lx@minted@newminted#1{\@ifnextchar[{\lx@minted@nmd@opt#1}{\lx@minted@nmd@noopt#1}}
\def\lx@minted@nmd@noopt#1#2#3{#1{#2code}{#2}{#3}}
\def\lx@minted@nmd@opt#1[#2]#3#4{\ifstrempty{#2}{#1{#3code}}{#1{#2}}{#3}{#4}}
\def\lx@minted@newminted@vII{\lx@minted@newminted\lx@minted@nmd@def@vII}
\def\lx@minted@newminted@vIII{\lx@minted@newminted\lx@minted@nmd@def@vIII}
\def\lx@minted@nmd@def@vII#1#2#3{%
  \newenvironment{#1}{\VerbatimEnvironment\begin{minted}[#3]{#2}}{\end{minted}}%
  \newenvironment{#1*}[1]{\VerbatimEnvironment\begin{minted}[#3,##1]{#2}}{\end{minted}}}
\begingroup\catcode`\^^M=\active%
\gdef\lx@minted@nmd@def@vIII#1#2#3{%
  \expandafter\def\csname #1@i\endcsname##1{\begin{minted}[#3,##1]{#2}^^M}%
  \newenvironment{#1}{\VerbatimEnvironment\FVExtraReadOArgBeforeVEnv{\csname #1@i\endcsname}}{\end{minted}}%
  \newenvironment{#1*}[1]{\VerbatimEnvironment\begin{minted}[#3,##1]{#2}}{\end{minted}}}%
\endgroup
\def\newmintedfile{\@ifnextchar[\lx@minted@nmf@opt\lx@minted@nmf@noopt}
\def\lx@minted@nmf@opt[#1]#2#3{\ifstrempty{#1}{\lx@minted@nmf@def{#2file}}{\lx@minted@nmf@def{#1}}{#2}{#3}}
\def\lx@minted@nmf@noopt#1#2{\lx@minted@nmf@def{#1file}{#1}{#2}}
\def\lx@minted@nmf@def#1#2#3{\expandafter\newcommand\csname #1\endcsname[2][]{\inputminted[#3,##1]{#2}{##2}}}
\def\minted@styledeffallback{\def\PYG##1##2{##2}\def\PYGZbs{\char`\\}\def\PYGZus{\char`\_}\def\PYGZob{\char`\{}%
  \def\PYGZcb{\char`\}}\def\PYGZca{\char`\^}\def\PYGZam{\char`\&}\def\PYGZlt{\char`\<}\def\PYGZgt{\char`\>}%
  \def\PYGZsh{\char`\#}\def\PYGZpc{\char`\%}\def\PYGZdl{\char`\$}\def\PYGZhy{\char`\-}\def\PYGZsq{\char`\'}%
  \def\PYGZdq{\char`\"}\def\PYGZti{\char`\~}}
"#
  );
  DefMacro!("\\lx@minted@mint{}{}{}", sub[(lang, defined, own)] {
    minted_lstinline(&lang, false, &[Some(&defined), Some(&own)])
  });
  DefMacro!("\\lx@minted@mintinline{}{}{}", sub[(lang, defined, own)] {
    minted_lstinline(&lang, true, &[Some(&defined), Some(&own)])
  });
  // `\setminted[<lang>]{<opts>}` and `\setmintedinline` add to the options every later minted command (of that
  // language) runs under, in the current group (minted.sty:1633-1646, `\pgfkeys` in `/minted/global` or
  // `/minted/lexer`; minted2.sty:1011-1020, `\setkeys{minted@opt@g}`, local `\@namedef`s). Guard
  // `perfect_kernel_batchmintedkeys::setminted_options_reach_every_listing`.
  DefPrimitive!("\\setminted[]{}", sub[(lang, opts)] {
    minted_set_options(lang.as_ref(), &opts, false);
  });
  DefPrimitive!("\\setmintedinline[]{}", sub[(lang, opts)] {
    minted_set_options(lang.as_ref(), &opts, true);
  });
  // `\usemintedstyle[<lang>]{<style>}` is `\setminted[<lang>]{style=<style>}` (minted.sty:1647, minted2.sty:1024): the
  // style a cached listing takes its colours from.
  DefPrimitive!("\\usemintedstyle[]{}", sub[(lang, style)] {
    let mut opts = Tokenize!("style=").unlist();
    opts.push(T_BEGIN!());
    opts.extend(style.unlist());
    opts.push(T_END!());
    minted_set_options(lang.as_ref(), &Tokens::new(opts), false);
  });
  // A document's `\SetupFloatingEnvironment{listing}{…}` is newfloat's (newfloat_sty.rs, newfloat.sty:304), loaded with
  // minted's `newfloat` option above or by the document; minted itself makes none (minted.sty), so on its float.sty
  // route without newfloat it is undefined in pdflatex. The no-op here stands in only then (Perl has no minted binding):
  // before, it replaced newfloat's on the newfloat route too (2306.12224, 2405.15425, 2411.16612, 2507.09840,
  // 2510.09447; review rev78s2 finding 4; KNOWN_PERL_ERRORS #1138).
  if !is_defined("\\SetupFloatingEnvironment") {
    def_macro_noop("\\SetupFloatingEnvironment{}{}")?;
  }
  // `\mint[opts]` and `\mintinline[opts]` run under their options (minted.sty `\RobustMintProcess`,
  // `\RobustMintInlineProcess`). Guard `perfect_kernel_batchmintedkeys::mint_and_mintinline_apply_their_options`.
  DefMacro!("\\mint[]{}", sub[(opts, lang)] {
    minted_lstinline(&lang, false, &[opts.as_ref()])
  });
  // `\mintinline[opts]{lang}{code}` — beyond-Perl frozencache color path.
  // Without a cache for its style, or under an escape key (`minted_cache_style`), the code is left in the stream for
  // `\lstinline[<the options as listings keys>]` (`minted_lstinline`). With one we read the code verbatim (mirroring
  // `\lx@lstinline`) and emit a colored inline `ltx_lstlisting` span on a content-match hit, of the options only the
  // font and quotes applying; a miss hands the code read back to `\lstinline`, between its own delimiters.
  // (OXIDIZED_DESIGN_DIVERGENCES #157.)
  {
    let cs = T_CS!("\\mintinline");
    let params = parse_parameters("[]{}", &cs, true)?;
    let expansion: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |args: Vec<ArgWrap>| {
        let mut it = args.into_iter();
        let opts = it.next().and_then(|a| a.owned_tokens());
        let lang = it.next().and_then(|a| a.owned_tokens()).unwrap_or_default();
        let listing = minted_cache_style(Some(&lang), true, &[opts.as_ref()]).filter(|listing| {
          !listing.escapes && crate::minted_frozencache::cache_available(&listing.style)
        });
        let Some(listing) = listing else {
          // Delegate to \lstinline, which reads the following {code} verbatim.
          return Ok(minted_lstinline(&lang, true, &[opts.as_ref()]));
        };
        // Read the verbatim code ourselves (mirror \lx@lstinline listings.sty:2076-2108), as `\lstinline[<minted's
        // keys>]` reads it: without listings' `mathescape`, which minted's reset turns off.
        let init = read_token()?;
        let until = init.as_ref().map(|t| {
          if t.get_catcode() == Catcode::BEGIN {
            T_END!()
          } else {
            *t
          }
        });
        let verbatim_chars = ['%', '\\', '{', '}', '$', '&', '#', '^', '_', '~'];
        let saved: Vec<(char, Catcode)> = verbatim_chars
          .iter()
          .map(|&c| (c, lookup_catcode(c).unwrap_or(Catcode::OTHER)))
          .collect();
        push_frame();
        for c in verbatim_chars {
          assign_catcode(c, Catcode::OTHER, Some(Scope::Local));
        }
        assign_value("LST@mathescape", Stored::Tokens(Tokenize!("false")), None);
        let (body, close_counted) = listings_read_raw_string(until.as_ref(), &saved, false)?;
        pop_frame()?;
        // The `{` delimiter's count, as \lx@lstinline (the `{…}` output below re-counts as a pair).
        settle_verbatim_brace_ledger(init.as_ref(), close_counted);
        // An end of line in the code is the space token TeX read it as, the one space minted hands Pygments: a
        // macro's argument `\coqin{rank⏎ true}` (1904.02809).
        let body = body.replace('\n', " ");
        let Some(segs) = crate::minted_frozencache::inline_body(
          &body,
          &listing.style,
          listing.upquote,
          listing.gobble,
        ) else {
          // A miss: `\lstinline[<keys>]` reads the code back between its delimiters (a `{…}` body is balanced, a
          // `|…|` one holds no `|`), as it reads it when there is no cache.
          let mut out = minted_lstinline(&lang, true, &[opts.as_ref()]).unlist();
          out.extend(init);
          out.extend(body.chars().map(|c| T_OTHER!(c.encode_utf8(&mut [0; 4]))));
          out.extend(until);
          return Ok(Tokens::new(out));
        };
        // The font in a group of its own: `\@listings@inline` digests its argument ungrouped (2511.15479's footnote
        // size ran to the end of the document).
        let mut out = vec![
          T_CS!("\\leavevmode"),
          T_CS!("\\@listings@inline"),
          T_BEGIN!(),
          T_BEGIN!(),
        ];
        out.extend(listing.font);
        out.extend(segs);
        out.extend([T_END!(), T_END!()]);
        Ok(Tokens::new(out))
      },
    )));
    def_macro(cs, params, expansion, None)?;
  }
  // \begin{minted}[opts]{language} — port of Perl mintedEnvBody
  // (minted.sty.ltxml L68-85). Read raw input lines until \end{minted},
  // then dispatch to listings' lst_process_display, mirroring Perl's
  // `bgroup; current_environment=lstlisting; lstProcessDisplay(...)`.
  // Without this, the legacy `\begin{minted} -> \begin{lstlisting}`
  // expansion lets lstlisting swallow the rest of the file because
  // it never sees its own `\end{lstlisting}` marker (the user wrote
  // `\end{minted}`).
  use latexml_core::stomach::bgroup;
  use latexml_package::package::listings_sty::{
    fancyvrb_read_raw_lines, listings_read_raw_string, settle_verbatim_brace_ledger,
  };
  // `\begin{minted}` of each version, made the public name by the dispatch below.
  for (name, version) in [
    ("\\lx@minted@begin@vII", MintedVersion::V2),
    ("\\lx@minted@begin@vIII", MintedVersion::V3),
  ] {
    let cs = T_CS!(name);
    // `\begin{minted}[opts]{language}`. Previously the `[opts]` were dropped, so
    // `escapeinside=!!` never reached the listings tokenizer: an inline
    // `!$\label{…}$!` was emitted as literal code, its `\label` never ran, and
    // `\ref` to that line vanished (html_feedback#1028, arXiv:2308.03276;
    // OXIDIZED_DESIGN #127). We now feed both the `{language}` and the options
    // through `\lstset{…}` (the same activation `\begin{lstlisting}` uses), so
    // minted's `escapeinside`/`mathescape` — shared verbatim with the listings
    // substrate — take effect and the language activates listings' keyword/string/
    // comment highlighting; minted's own keys map to listings' or are dropped (`minted_key`).
    // Scoped to the environment's `bgroup`.
    let params = parse_parameters("[]{}", &cs, true)?;
    let expansion: Option<ExpansionBody> = Some(ExpansionBody::Closure(Rc::new(
      move |args: Vec<ArgWrap>| {
        // args[0] = `[opts]` (optional); args[1] = `{language}`.
        let mut it = args.into_iter();
        let opts = it.next().and_then(|a| a.owned_tokens());
        let lang = it.next().and_then(|a| a.owned_tokens());
        bgroup();
        assign_value(
          "current_environment",
          Stored::String(pin("lstlisting")),
          None,
        );
        def_macro(
          T_CS!("\\@currenvir"),
          None,
          Tokens!(T_OTHER!("lstlisting")),
          None,
        )?;
        // Feed `<minted_lst_reset>,language=<lang>,<opts>` to `\lstset`. The language activates the
        // listings language pack for keyword/string/comment highlighting; matching
        // is case-insensitive and an unknown language (e.g. `lean4`) is a silent
        // no-op, so passing minted's Pygments lexer name verbatim degrades to the
        // old plain rendering rather than erroring. The `[opts]` still ride along
        // for `escapeinside`/`mathescape` (html_feedback#1028); `linenos` numbers the lines (2112.05682,
        // ar5iv issue 193); `fontsize` sets the font, `bgcolor`… no longer warn (2103.00587, 2111.00655).
        let mut kv = minted_lst_keys(lang.as_ref(), false, Some(version), &[opts.as_ref()]);
        let _ = digest(Tokens::new(
          std::iter::once(T_CS!("\\lstset"))
            .chain(std::iter::once(T_BEGIN!()))
            .chain(kv.iter().cloned())
            .chain(std::iter::once(T_END!()))
            .collect(),
        ));
        // fancyvrb.sty:295-297/386-403: a user environment that wraps minted
        // with `\VerbatimEnvironment` (RetoMatematico.cls:174 `{codigo}` =
        // `{\VerbatimEnvironment\begin{minted}[…]{#1}}{\end{minted}}`) names the
        // environment whose `\end` closes the verbatim body — the OUTERMOST, as
        // `\FV@EnvironName` is set only while still `\relax` — and the name is
        // reset once read. Reading to a literal `\end{minted}` ran past
        // `\end{codigo}` and swallowed the rest of the document
        // (retomatematico-ejemplo, recall 53 %). Guard:
        // `perfect_kernel_batch56::verbatim_environment_wrapper_ends_minted`.
        let fv_name = T_CS!("\\FV@EnvironName");
        let env_name =
          if lookup_meaning(&fv_name).is_some() && !x_equals(&fv_name, &T_CS!("\\relax")) {
            let name = Expand!(Tokens!(fv_name)).to_string();
            Let!(fv_name, T_CS!("\\relax"), Scope::Global);
            name
          } else {
            "minted".to_string()
          };
        // Text after the `\begin` line's arguments is fancyvrb's to scan (both versions); minted 3's `VerbatimBuffer`
        // reads a `[` there as options (fancyvrb.sty:93-98), minted 2's `VerbatimOut` errs (minted2.sty:1133).
        let raw = fancyvrb_read_raw_lines(&env_name, matches!(version, MintedVersion::V3));
        let text = minted_autogobble(raw, lang.as_ref(), &[opts.as_ref()], version)?;
        // Beyond-Perl: if a `_minted/` frozencache holds this block's Pygments
        // colors (content-match on the normalized body), emit colored listing
        // lines; otherwise keep the exact uncolored listings path.
        // (OXIDIZED_DESIGN_DIVERGENCES #157.)
        let result = minted_display(lang.as_ref(), &[opts.as_ref()], &text, &mut kv)?;
        // As `\inputminted`: close the key-scoping `bgroup()` here and emit the `\begingroup` token opener for the
        // listing's own group, its keys replayed there as `\begin{lstlisting}`'s are: the language class and the
        // `frame`/`numbers` preamble hooks (2104.01661, `\newminted{cpp}`).
        egroup()?;
        let mut out = lst_group_opener_keys("minted", kv);
        // An escape's TeX runs under minted's style macros (minted.sty `\minted@defstyle`, in the listing's group).
        out.push(T_CS!("\\minted@styledeffallback"));
        out.extend(result);
        let mut end_tokens = vec![T_CS!("\\end"), T_BEGIN!()];
        end_tokens.extend(ExplodeText!(env_name));
        end_tokens.push(T_END!());
        unread_expansion(Tokens::new(end_tokens));
        Ok(Tokens::new(out))
      },
    )));
    def_macro(cs, params, expansion, None)?;
  }
  DefMacro!(T_CS!("\\end{minted}"), None, Tokens!());
  DefMacro!(T_CS!("\\endminted"), None, Tokens!());
  // minted.sty:1931-1944: `listing` is a float type of its own, numbered apart from the figures (within the
  // `section`/`chapter` option's counter): with the `newfloat` option newfloat's `\DeclareFloatingEnvironment
  // [fileext=lol,placement=tbp]{listing}` (2411.16612), else float.sty's `\newfloat{listing}{tbp}{lol}` named
  // `\floatname{listing}{\listingscaption}`, which a `\renewcommand{\listingscaption}{…}` renames ("JSON 1",
  // 1902.08498; "Code snippet 1", 2609.21330; "Listing 1: …", 2102.00527). Perl's ar5iv-bindings minted.sty.ltxml:110-111
  // make it a `{figure}`, so a listing printed "Figure 1" and took the figures' numbers, and wrapfig's
  // `{wrapfloat}{listing}` met a float type with no counter (KNOWN_PERL_ERRORS #1123). Guards
  // `perfect_kernel_batch78s::{minted_listing_is_a_float_of_its_own, minted_listing_is_float_sty_s_by_default}`.
  let within = minted_within
    .map(|within| s!("within={within},"))
    .unwrap_or_default();
  if minted_newfloat {
    RawTeX!(&s!(
      r"\DeclareFloatingEnvironment[{within}fileext=lol,placement=tbp]{{listing}}"
    ));
  } else {
    let within = minted_within
      .map(|within| s!("[{within}]"))
      .unwrap_or_default();
    RawTeX!(&s!(
      r"\newfloat{{listing}}{{tbp}}{{lol}}{within}\floatname{{listing}}{{\listingscaption}}"
    ));
  }
  // A minted before 2.0 (1.x, to 2011/09/17), bound as minted 2: one Info naming the version (`\ver@minted.sty`).
  DefPrimitive!("\\lx@minted@readasvII", sub[()] {
    let provided = Expand!(Tokens!(T_CS!("\\ver@minted.sty"))).to_string();
    let version = provided
      .split_whitespace()
      .find(|word| {
        word
          .strip_prefix('v')
          .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
      })
      .map(|version| s!(" {version}"))
      .unwrap_or_default();
    Info!(
      "bindings",
      "minted.sty",
      s!("minted.sty{version} predates minted 2.0 (2013/07/30); its commands are read as minted 2's")
    );
  });
  // The dispatch (BM's design, as zref_clever_sty.rs; OXIDIZED_DESIGN_DIVERGENCES #157): at the end of the package, when
  // `\ver@minted.sty` holds the date the loaded minted provides, `\@ifpackagelater` makes `\begin{minted}`,
  // `\inputminted` and `\newminted` the internals of minted 3 (3.0.0, 2024/09/22, on) or of minted 2. The other names
  // are shared; `\newmintedfile`, `\newminted*` and tcolorbox's minted engine reach the version through the names they
  // call. No version steps aside: the raw minted needs shell escape, so every listing would be lost.
  RawTeX!(
    r"\def\lx@minted@bind#1{%
  \global\expandafter\let\csname begin{minted}\expandafter\endcsname\csname lx@minted@begin@#1\endcsname
  \global\expandafter\let\expandafter\inputminted\csname lx@minted@inputminted@#1\endcsname
  \global\expandafter\let\expandafter\newminted\csname lx@minted@newminted@#1\endcsname}
\AtEndOfPackage{\@ifpackagelater{minted}{2024/09/22}{\lx@minted@bind{vIII}}%
  {\@ifpackagelater{minted}{2013/07/30}{}{\lx@minted@readasvII}\lx@minted@bind{vII}}}"
  );
});

/// `\inputminted[<opts>]{<lang>}{<file>}` of minted `version`.
fn minted_inputminted(
  opts: Option<Tokens>,
  lang: Tokens,
  file_arg: Tokens,
  version: MintedVersion,
) -> Result<Tokens> {
  // The file name is expanded, as minted's `\input` of it does and as
  // `\lstinputlisting` does: tcolorbox's minted library reads a listing back
  // from `\minted@outputdir <jobname>.listing` (tcbminted.code.tex:49-55), and
  // the unexpanded `\minted@outputdir` missed the file, an empty listing
  // (tkz-grapheur-examples-integrals, 32 manuals of sweep #122; Perl alike).
  let file_str = Expand!(file_arg).to_string();
  // Read as `\lstinputlisting` reads (Perl listingsReadRawFile): the
  // session's virtual file store first (a file written by
  // `filecontents`/`\VerbatimOut` lives only there, batch 56cv), then
  // `find_file` — whose extensionless hit may itself be a store key
  // (tutodoc-en/fr) — and an `I/O` error when the file is nowhere (minted.sty
  // :1420 `\minted@error{Cannot find input file …}`).
  let contents = listings_read_raw_file(file_str.trim())?.unwrap_or_default();
  let contents = minted_autogobble(contents, Some(&lang), &[opts.as_ref()], version)?;
  // The language and the options apply as `\begin{minted}`'s do (minted.sty `\inputminted` typesets the file as
  // that environment's body; Perl's binding expands to `\begin{minted}{lang}`): `[firstline=2]` starts at the
  // file's second line. tcolorbox's minted engine hands every listing minted's own keys (`autogobble`, `fontsize`,
  // tcbminted.code.tex:114). Guard
  // `perfect_kernel_batchmintedkeys::inputminted_applies_its_options`.
  let mut kv = minted_lst_keys(Some(&lang), false, Some(version), &[opts.as_ref()]);
  bgroup();
  let mut reset = vec![T_CS!("\\lstset"), T_BEGIN!()];
  reset.extend(kv.iter().cloned());
  reset.push(T_END!());
  digest(Tokens::new(reset))?;
  assign_value(
    "current_environment",
    Stored::String(pin("lstlisting")),
    None,
  );
  def_macro(
    T_CS!("\\@currenvir"),
    None,
    Tokens!(T_OTHER!("lstlisting")),
    None,
  )?;
  // Beyond-Perl frozencache color path (see \begin{minted}); falls back to the
  // uncolored listings display on a cache miss / no `_minted/`.
  let result = minted_display(Some(&lang), &[opts.as_ref()], &contents, &mut kv)?;
  // The expansion-time `bgroup()` above only scopes the key activation and
  // is closed HERE; the listing's own group is the `\begingroup` TOKEN +
  // `\lx@lst@activate` emitted in stream order and closed by `\endgroup`
  // (`lst_scoped`) — `\begin{lstlisting}`'s 54x/55k contract. The former
  // align-neutral `\lx@hidden@egroup` closer (a) once got a `}` appended
  // that closed a tcolorbox/minipage around `\inputminted` (26-doc sweep-37
  // regression: algxpar-doc, tikzducks-doc, biblatex-oxref ×4, tcolorbox
  // posters) and (b) in a `p{}` cell hit the VBoxContents mode-switch frame
  // ("`\lx@hidden@egroup` Attempt to close a group that switched to mode
  // internal_vertical"). Guards:
  // `perfect_kernel_batch54::{inputminted_inside_a_minipage_keeps_its_box,
  // minted_in_a_p_column_keeps_the_cell}`.
  egroup()?;
  let mut out = lst_group_opener_keys("lstlisting", kv);
  out.push(T_CS!("\\minted@styledeffallback"));
  out.extend(result);
  Ok(Tokens::new(out))
}

/// minted's float options (minted.sty:155-165, read by `\ProcessPgfOptions{/minted/pkg}`, :282): `newfloat`
/// (`newfloat/.is if`: alone or `=true`; `=false` turns it off) and the listing counter's `within`, `chapter` or
/// `section`; each the last one given.
fn minted_float_options() -> (bool, Option<&'static str>) {
  let mut newfloat = false;
  let mut within = None;
  if let Some(options) = lookup_vecdeque("opt@minted.sty") {
    for option in options.iter() {
      let option = option.to_string();
      let (key, value) = option
        .split_once('=')
        .map_or((option.trim(), "true"), |(key, value)| {
          (key.trim(), value.trim())
        });
      match key {
        "newfloat" => newfloat = value != "false",
        "chapter" => within = Some("chapter"),
        "section" => within = Some("section"),
        _ => {},
      }
    }
  }
  (newfloat, within)
}
