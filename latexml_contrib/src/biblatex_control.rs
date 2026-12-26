//! What biblatex writes to its `.bcf` for biber, kept as the calls that say it, in the order they are made: the data
//! model, biblatex.def, the bibliography and the citation style, biblatex.cfg, the package options, the preamble
//! (biblatex.sty:16430-16446). They are read when a list is made from a `.bib` ([`request`]), and only then: a file the
//! binding stands in for is opened there.

use latexml_core::state::DocumentState;
use latexml_engine::biber::{
  Control, DECLARATIONS, Label, Request,
  calls::{Call, body, calls, without_comments},
  is_declaration,
};
use latexml_package::prelude::*;
use rustc_hash::FxHashSet;

use crate::biblatex_sty::blx_style_file_text;

#[derive(Clone)]
enum Said {
  Call(Call),
  /// The calls of a file that is not loaded: its name and extension.
  File(String, &'static str),
  /// `\\begin{document}`: the preamble is known.
  Document,
}

/// Emptied at package load.
static SAID: DocumentState<Vec<Said>> = DocumentState::new("biblatex_control");

/// Begins the record as biblatex.sty does, and defines the declarations a style file or the preamble makes. Their bodies
/// never run in the text (`\step` of cnltx.bbx:210, witnesses cnltx_en, endiagram_en, chemformula-manual; guard
/// `perfect_kernel_batch54::bbx_declaration_bodies_are_absorbed`).
pub(crate) fn define_declarations() -> Result<()> {
  SAID.update(Vec::clear);
  say_file("blx-dm", "def");
  say_file("biblatex", "def");
  for (name, arguments) in DECLARATIONS {
    let optional = arguments.starts_with('[');
    DefPrimitive!(&s!("\\{name}{arguments}"), sub[args] {
      let text = |arg: ArgWrap| if arg.is_none() { String::new() } else { arg.to_string() };
      let mut texts = args.into_iter().map(text);
      let options = if optional { texts.next() } else { None };
      say(Call { name: name.to_string(), options, groups: texts.collect() });
    });
  }
  DefPrimitive!("\\biblatex@control@complete", {
    SAID.update(|said| said.push(Said::Document));
  });
  at_begin_document(TokenizeInternal!(r"\biblatex@control@complete"))
}

pub(crate) fn say(call: Call) { SAID.update(|said| said.push(Said::Call(call))); }

/// The options `list`, for the entry types `types` or for all.
pub(crate) fn say_options(types: Option<String>, list: &str) {
  say(Call {
    name:    "ExecuteBibliographyOptions".to_string(),
    options: types,
    groups:  vec![list.to_string()],
  });
}

/// The file `name.ext` declares here, though the binding does not load it.
pub(crate) fn say_file(name: &str, ext: &'static str) {
  SAID.update(|said| said.push(Said::File(name.to_string(), ext)));
}

/// The options that a package around biblatex sets after it loads `style`: `\def\cms@notes{\RequirePackage[style=…]
/// {biblatex}\ExecuteBibliographyOptions{…}}` (biblatex-chicago.sty:77-145).
pub(crate) fn wrapper_options(package: &str, style: &str) -> Vec<String> {
  let text = without_comments(&blx_style_file_text(package, "sty").unwrap_or_default());
  let loads = |code: &Call| code.name == "RequirePackage" && code.setting("style") == Some(style);
  let mut macros = body(&text).into_iter().map(|call| body(call.group(0)));
  let own = macros
    .find(|code| code.iter().any(loads))
    .unwrap_or_default();
  let options = own
    .iter()
    .filter(|call| call.name == "ExecuteBibliographyOptions");
  options.map(|call| call.group(0).to_string()).collect()
}

/// What biber is asked to make of a `.bib` that `cited` cites; `None` where the document does not load biblatex, has
/// BibTeX make its list, or is a saved XML, whose preamble is not known.
pub fn request(cited: Vec<String>) -> Option<Request> {
  let said = SAID.read(Vec::clone);
  if !said.iter().any(|said| matches!(said, Said::Document)) {
    return None;
  }
  let mut control = Control::default();
  let mut read = FxHashSet::default();
  for said in &said {
    match said {
      Said::Call(call) => control.declare(call),
      Said::File(name, ext) => declare_file(&mut control, name, ext, &mut read),
      Said::Document => {},
    }
  }
  let expanded = |name: &str| {
    let text = do_expand_partially(Tokens::new(vec![T_CS!(name)])).ok()?;
    Some(text.to_string().trim().to_string())
  };
  let request = Request {
    control,
    cited,
    others: Label {
      printed: expanded("\\labelalphaothers").unwrap_or_default(),
      sorted:  expanded("\\sortalphaothers").unwrap_or_default(),
    },
  };
  request.is_for_biber().then_some(request)
}

/// The declarations at the top level of `name.ext`, those of the style it requires where it does; a file counts once.
fn declare_file(
  control: &mut Control,
  name: &str,
  ext: &'static str,
  read: &mut FxHashSet<String>,
) {
  if !read.insert(s!("{name}.{ext}")) {
    return;
  }
  let Some(text) = blx_style_file_text(name, ext) else {
    return;
  };
  let requires = |call: &str| matches!(call, "RequireBibliographyStyle" | "RequireCitationStyle");
  for call in calls(&without_comments(&text), |call| {
    requires(call) || is_declaration(call)
  }) {
    if requires(&call.name) {
      declare_file(control, call.group(0).trim(), ext, read);
    } else {
      control.declare(&call);
    }
  }
}
