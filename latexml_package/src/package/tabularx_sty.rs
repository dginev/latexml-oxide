use crate::{engine::tex_tables::restore_dollar_outside_alignment, prelude::*};

LoadDefinitions!({
  RequirePackage!("array");

  // \tabularx{Dimension}[]{}
  // Inside the environment `X` is tabularx's own column whatever the document made of it: tabularx.sty's
  // `\TX@endtabularx` runs `\TX@newcol` = `\newcol@{X}[0]{p{\TX@col@width}}` (tabularx.sty:90, :157-158) before it
  // reads the preamble, so a document's `\newcolumntype{X}[1]{…p{#1}}` does not reach it (2606.05563: `|l|c|X|` read
  // `|` as the width of every X cell; KNOWN_PERL_ERRORS #463).
  // `\let\verb\TX@verb` (tabularx.sty:91): within the environment `\verb` ends at its delimiter token however it was
  // read, so a `\verb` in a cell's pre-read argument is whole (2404.06128, 2309.04295).
  DefMacro!(
    "\\tabularx{}[]{}",
    "\\let\\verb\\TX@verb\\let\\NC@rewrite@X\\lx@tabularx@X\\@tabular@bindings{#3}[vattach=#2,width=#1]\\@@tabularx{#1}[#2]{#3}\\lx@let@tabarray@peek{#2}\\lx@begin@alignment"
  );
  DefMacro!("\\TX@verb", { braced_verb_group()? });
  DefMacro!("\\endtabularx", "\\lx@end@alignment\\@end@tabularx");
  DefPrimitive!(T_CS!("\\@end@tabularx"), None, {
    egroup()?;
    restore_dollar_outside_alignment();
  });
  DefConstructor!("\\@@tabularx{Dimension} OptionalPosition Undigested DigestedBody",
    "#4",
    reversion => "\\begin{tabularx}{#1}[#2]{#3}#4\\end{tabularx}",
    sizer => "#4",
    before_digest => { bgroup(); },
    mode => "restricted_horizontal");

  // Like p, but w/o explicit width... The paragraph box's `\parindent\z@` (tabularx.sty's `p{\TX@col@width}`,
  // `\@startpbox`'s `\@arrayparboxrestore`, latex.ltx:16278).
  DefColumnType!("X", {
    with_building_template(|template| {
      template.add_column(Cell {
        before: Some(Tokens!(
          T_CS!("\\vtop"),
          T_BEGIN!(),
          T_CS!("\\lx@restore@interline"),
          T_CS!("\\parindent"),
          T_CS!("\\z@")
        )),
        after: Some(Tokens!(T_END!())),
        align: Some(Align::Justify),
        ..Cell::default()
      })
    });
  });
  Let!("\\lx@tabularx@X", "\\NC@rewrite@X");
});

/// tabularx's `\verb`: `\TX@vb` (tabularx.sty:209) reads a delimited argument, so a delimiter within braces does not end
/// it (`\verb|n_{a|b}|`, 2609.37740; tex.web §399). The kernel's reading stops at the first delimiter: while the text read
/// leaves a brace open, the delimiter was the text's and the reading goes on to the next.
pub(crate) fn braced_verb_group() -> Result<Tokens> {
  use engine::latex_constructs::read_verb_invocation;
  let Some(mut verb) = read_verb_invocation(true)? else {
    return Ok(Tokens!());
  };
  while let Some((delimiter, body)) = verb_parts(&verb)
    && leaves_brace_open(&body)
  {
    unread_one(delimiter);
    let Some((_, more)) = read_verb_invocation(true)?.and_then(|next| verb_parts(&next)) else {
      break;
    };
    verb.pop();
    verb.push(delimiter);
    verb.extend(more);
    verb.push(T_END!());
  }
  let mut result = vec![T_CS!("\\lx@hidden@bgroup")];
  result.extend(verb);
  result.push(T_CS!("\\verb@egroup"));
  Ok(Tokens::new(result))
}

/// The delimiter and the text of a read `\verb`: the last two arguments of its `\@internal@verb{<star>}{<delimiter>}{<text>}`.
fn verb_parts(verb: &[Token]) -> Option<(Token, Vec<Token>)> {
  let start = verb.iter().position(|t| *t == T_CS!("\\@internal@verb"))? + 1;
  // `{}` or `{*}`
  let star = 2 + usize::from(verb.get(start + 1)?.get_catcode() != Catcode::END);
  let delimiter = *verb.get(start + star + 1)?;
  Some((
    delimiter,
    verb.get(start + star + 4..verb.len() - 1)?.to_vec(),
  ))
}

/// Whether verbatim text opens a brace it does not close; an escaped one (`\{`) is a command to TeX, which read the
/// text before its catcodes changed.
fn leaves_brace_open(body: &[Token]) -> bool {
  let (mut depth, mut escaped) = (0i32, false);
  for t in body {
    let brace = t.with_str(|s| match s {
      "{" => 1,
      "}" => -1,
      _ => 0,
    });
    if !escaped {
      depth += brace;
    }
    escaped = !escaped && t.get_catcode() != Catcode::CS && t.with_str(|s| s == "\\");
  }
  depth > 0
}
