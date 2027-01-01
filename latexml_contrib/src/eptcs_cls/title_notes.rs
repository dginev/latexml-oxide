//! The notes at the foot of eptcs.cls's first page: two boxes its `\@maketitle` (:114-164) sets with `\raisebox`, the
//! publication status, then the copyright and the licence. They say what the shipped version of the class says (v1.5
//! links the 3.0 licences, v1.7 the 4.0 ones), without the page range and the words for a field the paper left out.
use latexml_engine::frontmatter_stores::parameterless_body;
use latexml_package::prelude::{tokens_read_argument as read_argument, *};

pub(super) fn load() -> Result<()> {
  RawTeX!(
    r"\let\lx@eptcs@authorrunning\authorrunning
\let\lx@eptcs@maketitle\@maketitle
\def\@maketitle{\begingroup\let\raisebox\lx@eptcs@status@box\lx@eptcs@maketitle\endgroup}
\def\lx@eptcs@status@box#1[#2][#3]#4{%
  \let\raisebox\lx@eptcs@rights@box
  \lx@eptcs@status{\lx@eptcs@note{publication}{}{#4}}}
\def\lx@eptcs@rights@box#1[#2][#3]#4{%
  \ifpublicdomain\lx@eptcs@note{license}{}{#4}\else
    \ifcopyright\lx@eptcs@holders{\lx@eptcs@note{copyright}{\creativecommonsfalse}{#4}}\fi
    \ifcreativecommons\lx@eptcs@note{license}{\copyrightfalse}{#4}\fi\fi}
\def\lx@eptcs@unboxed{\let\footnotesize\relax\def\makebox[##1][##2]{}%
  \expandafter\let\csname begin{tabular}\endcsname\@gobble\expandafter\let\csname end{tabular}\endcsname\@empty}
\let\lx@eptcs@status\@firstofone\let\lx@eptcs@holders\@firstofone"
  );
  // Before the class provides its own words for the fields the paper did not set (:73-93; v1.2 at its end).
  AddToMacro!("\\lx@maketitle@begin", "\\lx@eptcs@unset@fields");
  DefPrimitive!("\\lx@eptcs@unset@fields", {
    let gobble = |note| let_i(&T_CS!(note), &T_CS!("\\@gobble"), Some(Scope::Global));
    // (v1.2's status of a `replacement` names no event)
    let replaces = x_equals(&T_CS!("\\ifreplacement"), &T_CS!("\\iftrue"));
    let event = field_body(&T_CS!("\\event"));
    if !is_defined("\\publicationstatus") && !replaces && event.is_none_or(|event| event.is_empty())
    {
      gobble("\\lx@eptcs@status");
    }
    if !is_defined("\\copyrightholders")
      && x_equals(
        &T_CS!("\\authorrunning"),
        &T_CS!("\\lx@eptcs@authorrunning"),
      )
    {
      gobble("\\lx@eptcs@holders");
    }
  });
  // `{<role>}{<switch>}{<box>}`: a note is set when the class's `\maketitle` is over, so it holds the fields' values.
  DefMacro!("\\lx@eptcs@note{}{}{}", sub[(role, switch, content)] {
    let mut note = vec![T_CS!("\\lx@eptcs@unboxed")];
    note.extend(switch.unlist());
    let content = without_page_range(filled(content.unlist(), &mut Vec::new()));
    if role.to_string() == "publication" {
      note.extend(content);
    } else {
      // (the class breaks these sentences to fit its box)
      note.extend(content.into_iter().map(|t| if t == T_CS!("\\\\") { T_SPACE!() } else { t }));
    }
    let mut call = vec![T_CS!("\\lx@add@pubnote"), T_OTHER!("[")];
    call.extend(ExplodeText!("role="));
    call.extend(role.unlist());
    call.extend([T_OTHER!("]"), T_BEGIN!()]);
    call.extend(note);
    call.push(T_END!());
    Ok(Tokens::new(call))
  });
  Ok(())
}

/// The body of a macro without arguments the class or the paper defined (ours keeps none for an empty definition,
/// `\def\where{}`); none for what `\protected@edef` keeps as well: a robust one (`\pageref`, made robust while the class
/// is read) and an active character (babel's `~`, 2404.14921).
fn field_body(name: &Token) -> Option<Vec<Token>> {
  let Stored::Expandable(defn) = lookup_meaning(name)? else {
    return None;
  };
  if defn.get_origin().is_latexml_owned() || name.code == Catcode::ACTIVE {
    return None;
  }
  let takes_arguments = defn
    .get_parameters()
    .is_some_and(|p| !p.get_parameters().is_empty());
  if defn.get_expansion().is_none() && !takes_arguments {
    return Some(Vec::new());
  }
  parameterless_body(name)
    .map(Tokens::unlist)
    .filter(|body| body.first() != Some(&T_CS!("\\protect")))
}

/// `content` with those macros replaced by what they hold now, an empty one by `\@empty`: still a token for the
/// `\ifx\where\empty` or the argument it stands in. One inside its own body, among `open`, stays (TeX would not end either).
fn filled(content: Vec<Token>, open: &mut Vec<Token>) -> Vec<Token> {
  let mut out = Vec::with_capacity(content.len());
  for token in content {
    match field_body(&token).filter(|_| !open.contains(&token)) {
      Some(body) if body.is_empty() => out.push(T_CS!("\\@empty")),
      Some(body) => {
        open.push(token);
        out.extend(filled(body, open));
        open.pop();
      },
      None => out.push(token),
    }
  }
  out
}

/// The status without its `, pp.\ \pageref*{FirstPage}--\pageref{LastPage}` (v1.2 writes one for each kind of volume) or
/// ` (pages \pageref{FirstPage}--\pageref{LastPage})`.
fn without_page_range(mut line: Vec<Token>) -> Vec<Token> {
  let is_pages = |tokens: &[Token]| {
    let text = Tokens::new(tokens.to_vec()).to_string();
    ["pp.", "pages"]
      .iter()
      .any(|word| text.trim_start().starts_with(word))
  };
  let mut at = 0;
  while at < line.len() {
    at += 1;
    if line[at - 1] != T_CS!("\\pageref") {
      continue;
    }
    let star = usize::from(line.get(at) == Some(&T_OTHER!("*")));
    let (label, end) = read_argument(&line, at + star);
    let closed = line.get(end) == Some(&T_OTHER!(")"));
    let opens = |t: &Token| *t == T_OTHER!(",") || closed && *t == T_OTHER!("(");
    let start = (0..at - 1)
      .rev()
      .find(|&open| opens(&line[open]) && is_pages(&line[open + 1..at]));
    if let Some(start) = start.filter(|_| Tokens::new(label).to_string() == "LastPage") {
      let end = end + usize::from(line[start] == T_OTHER!("("));
      line.drain(start..end);
      at = start;
    }
  }
  line
}
