//======================================================================
// Support for requiring "Resources", ie CSS, Javascript, whatever
#[derive(Debug, Clone, Default)]
pub struct Resource {
  pub name:     String,
  pub media:    String,
  pub mimetype: String,
  pub content:  String,
  /// Who required it; under `--nodefaultresources` only a binding's remote style sheet is linked (OD #1249).
  pub origin:   ResourceOrigin,
}

/// Who required a resource: a compiled binding, or the document (`\lxRequireResource`, a runtime binding, which may
/// sit beside the source). Not in Perl, whose `--nodefaultresources` drops every resource (Post/XSLT.pm:63-65).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ResourceOrigin {
  #[default]
  Document,
  Binding,
}

/// The class `add_resource` gives a remote resource a compiled binding required: post's `--nodefaultresources` keeps
/// such a style sheet and drops every other remote resource (DG ruling 2026-12-05, OD #1249).
pub const BINDING_RESOURCE_CLASS: &str = "ltx_binding_resource";

/// A resource linked where it lives, never read or copied (Perl Post/XSLT.pm:93): `http://`, `https://` or
/// protocol-relative `//`.
pub fn is_remote(src: &str) -> bool {
  src.starts_with("http://") || src.starts_with("https://") || src.starts_with("//")
}

pub fn resource_type(abbrev: &str) -> String {
  match abbrev {
    "css" => "text/css",
    "js" => "text/javascript",
    _ => "",
  }
  .to_string()
}
