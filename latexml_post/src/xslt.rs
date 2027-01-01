//! XSLT transformation processor.
//!
//! Port of `LaTeXML::Post::XSLT`.
//! Applies an XSLT stylesheet to transform the document (e.g., LaTeXML XML → HTML5).
//! Handles CSS/JS/icon resource copying.

use std::{
  cell::{Cell, RefCell},
  collections::HashSet,
  fs,
  path::{Path, PathBuf},
  sync::LazyLock,
};

use latexml_core::{
  document::resource::{BINDING_RESOURCE_CLASS, is_remote},
  util::pathname,
};
use libxml::{
  readonly::RoNode,
  tree::{Namespace, Node, NodeType},
};
use regex::Regex;
use rustc_hash::FxHashMap as HashMap;

use crate::{
  document::{PostDocument, PostDocumentOptions},
  processor::{PostError, ProcessResult, Processor},
};

/// The nested steps of a transformation (templates, `xsl:when`, `xsl:if`, …) libxslt stops at, as Perl sets it.
const XSLT_MAX_DEPTH: std::os::raw::c_int = 1000;

/// How deep the elements under `root` nest, itself the first. In document order and without an allocation, as the
/// transformation may have failed for lack of memory (2605.22454, 2606.19625).
fn element_depth(root: RoNode) -> usize {
  let (mut node, mut depth, mut deepest) = (root, 1, 1);
  loop {
    if let Some(child) = node.get_first_element_child() {
      node = child;
      depth += 1;
      deepest = deepest.max(depth);
      continue;
    }
    while node != root && node.get_next_element_sibling().is_none() {
      let Some(parent) = node.get_parent() else {
        return deepest;
      };
      node = parent;
      depth -= 1;
    }
    match node.get_next_element_sibling() {
      Some(next) if node != root => node = next,
      _ => return deepest,
    }
  }
}

/// Set libxslt's global template-recursion cap to Perl's value (1000) exactly
/// once per process. Mirrors `XML::LibXSLT->max_depth(1000)` in
/// `LaTeXML::Post::XSLT`. Prevents deeply-recursive stylesheet templates from
/// exhausting the C call stack (SIGSEGV) or RAM on pathological documents,
/// aborting the transform gracefully like Perl instead.
fn set_xslt_max_depth() {
  static SET_MAX_DEPTH: std::sync::Once = std::sync::Once::new();
  SET_MAX_DEPTH.call_once(|| {
    // SAFETY: `xsltMaxDepth` is libxslt's process-global recursion cap
    // (a plain C `int`, declared below with its C type). The libxslt crate
    // exposes no safe setter. `Once` guarantees a single writer; libxslt only
    // ever READS this value (when creating each transform context), so there
    // is no data race with concurrent transforms.
    #[cfg(any(unix, windows))]
    unsafe {
      xsltMaxDepth = XSLT_MAX_DEPTH;
    }
    // Any other platform: skip the write; libxslt's built-in default cap
    // of 3000 still bounds recursion, just above Perl's 1000.
  });
}

// libxslt's recursion cap (`XSLTPUBVAR int xsltMaxDepth`), declared here rather
// than taken from the crate's `libxslt::bindings::xsltMaxDepth`. Those
// pregenerated (bindgen-on-Linux) bindings pin the raw ELF symbol name with
// `#[link_name = "\u{1}xsltMaxDepth"]`, which fails to LINK on Mach-O where the
// C symbol is `_xsltMaxDepth` (macOS probe 2026-06-07 — the sole undefined
// symbol in the whole workspace link; see
// docs/archive/PORTABILITY_MACOS_PROBE_2026-06-07.md, WISDOM #56). A plain
// declaration gets the platform's own C-symbol decoration from rustc on ELF and
// Mach-O, dynamic or static, and on x64 COFF for the static vcpkg libxslt we
// link there (a DLL's data would need a `dllimport`, `#[link(kind = "dylib")]`);
// the libxslt crate's build script already puts the library on the link line.
//
// The reference is resolved at LINK time. The runtime lookup it replaces on
// unix, `dlsym(RTLD_DEFAULT, "xsltMaxDepth")`, only searches DYNAMIC symbol
// tables, so it silently skipped the write — leaving libxslt's 3000 — whenever
// the symbol was not in one: libxslt linked statically (the `LIBXSLT_STATIC`
// release binary, where the executable does not export the global), or not
// loaded at all (the `latexml_post` unit-test binary with dependencies at
// opt-level 1, whose live code has no other libxslt reference, so the linker's
// `--as-needed` dropped the library). A static libxslt 1.1.42 (the release
// build's, tools/build_static_libxml.sh) linked into a C program: `dlsym` NULL,
// the linked global 3000. `GetProcAddress` fails on Windows' static vcpkg
// libxslt for the same reason (WINDOWS_COMPATIBILITY_PLAN Phase 2.3).
#[cfg(any(unix, windows))]
#[allow(non_upper_case_globals)]
unsafe extern "C" {
  static mut xsltMaxDepth: std::os::raw::c_int;
}

#[cfg(all(test, any(unix, windows)))]
mod max_depth_tests {
  use crate::{
    document::{PostDocument, PostDocumentOptions},
    processor::Processor,
  };

  /// The write lands in the global libxslt reads: after `set_xslt_max_depth`
  /// it holds Perl's value (1000), not libxslt's compiled-in 3000.
  #[test]
  fn extern_static_sets_perl_parity_cap() {
    super::set_xslt_max_depth();
    // SAFETY: a by-value read of the process-global int after the Once-guarded
    // write; the declaration matches libxslt's C type.
    let val = unsafe { super::xsltMaxDepth };
    assert_eq!(val, 1000);
  }

  /// A named template that calls itself `$n` times, applied through the
  /// production `XSLT::process` path (which sets the cap under `XSLT_LOCK`).
  /// libxslt spends two depth units per level of this template (measured:
  /// `xsltproc --maxdepth 1000` aborts from n = 499, the default 3000 from
  /// n = 1499).
  fn apply_recursion(n: u32) -> Result<(), String> {
    const RECURSION_XSL: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:param name="n" select="0"/>
  <xsl:template match="/">
    <out><xsl:call-template name="down"><xsl:with-param name="k" select="$n"/></xsl:call-template></out>
  </xsl:template>
  <xsl:template name="down">
    <xsl:param name="k"/>
    <xsl:if test="$k &gt; 0">
      <xsl:call-template name="down"><xsl:with-param name="k" select="$k - 1"/></xsl:call-template>
    </xsl:if>
  </xsl:template>
</xsl:stylesheet>
"#;
    let dir = tempfile::tempdir().expect("tempdir");
    let xsl = dir.path().join("recursion.xsl");
    std::fs::write(&xsl, RECURSION_XSL).expect("write recursion.xsl");
    let mut params = rustc_hash::FxHashMap::default();
    params.insert("n".to_string(), n.to_string());
    let mut xslt =
      super::XSLT::new(xsl.to_str().unwrap(), params, true, None, vec![]).expect("XSLT processor");
    let doc = PostDocument::new_from_string(
      "<a><b/><b><c/><c/></b><b/></a>",
      PostDocumentOptions::default(),
    )
    .expect("parse <a>");
    xslt
      .process(doc, vec![])
      .map(|_| ())
      .map_err(|e| e.to_string())
  }

  /// End to end: a transform recursing past Perl's cap but within libxslt's
  /// default aborts, so the cap is the one libxslt applies; a shallower one
  /// completes, so the abort is the cap and not the stylesheet.
  #[test]
  fn transform_aborts_past_perls_recursion_depth() {
    assert!(
      apply_recursion(400).is_ok(),
      "a 400-level recursion (800 of 1000 depth units) must transform"
    );
    let (completed, libxslt_says) = with_fd2_captured(|| apply_recursion(700));
    let aborted = completed.expect_err(
      "a 700-level recursion (1400 depth units) must abort at Perl's cap of 1000, \
       not run on to libxslt's default of 3000",
    );
    assert!(
      aborted.ends_with(
        "(the tree's elements nest 3 deep; libxslt stops a transformation at 1000 nested steps, \
         several to an element)"
      ),
      "{aborted}"
    );
    if let Some(said) = libxslt_says {
      assert!(
        said.contains("potential infinite template recursion"),
        "{said}"
      );
    }
  }

  /// Run `f` with file descriptor 2 pointed at a temporary file, and return what
  /// was written there: libxslt reports the aborted recursion (and its template
  /// stack) with C `fprintf(stderr, …)`, below any Rust output capture, so without
  /// this the report would reach the terminal of whoever runs the suite.
  #[cfg(unix)]
  fn with_fd2_captured<T>(f: impl FnOnce() -> T) -> (T, Option<String>) {
    use std::{
      io::{Read, Seek},
      os::fd::OwnedFd,
    };
    /// Points fd 2 back at its saved copy when dropped — on a panic in `f` too; the copy closes after.
    struct Restore(OwnedFd);
    impl Drop for Restore {
      fn drop(&mut self) { let _ = rustix::stdio::dup2_stderr(&self.0); }
    }
    let mut sink = tempfile::tempfile().expect("tempfile");
    let restore = Restore(rustix::io::dup(std::io::stderr()).expect("dup(2)"));
    rustix::stdio::dup2_stderr(&sink).expect("dup2 onto fd 2");
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    drop(restore);
    let mut text = String::new();
    sink.rewind().expect("rewind");
    sink.read_to_string(&mut text).expect("read captured fd 2");
    match out {
      Ok(out) => (out, Some(text)),
      Err(panic) => {
        // The panic message went to the captured fd 2: show it before unwinding on.
        eprint!("{text}");
        std::panic::resume_unwind(panic)
      },
    }
  }
  #[cfg(not(unix))]
  fn with_fd2_captured<T>(f: impl FnOnce() -> T) -> (T, Option<String>) { (f(), None) }
}

#[cfg(test)]
mod local_stylesheet_tests {
  use crate::{
    document::{PostDocument, PostDocumentOptions},
    processor::Processor,
  };

  fn marker_xsl(marker: &str) -> String {
    format!(
      r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:template match="/"><out>{marker}</out></xsl:template>
</xsl:stylesheet>
"#
    )
  }

  fn apply(xsl: &std::path::Path) -> String {
    let mut xslt = super::XSLT::new(
      xsl.to_str().unwrap(),
      Default::default(),
      true,
      None,
      vec![],
    )
    .expect("XSLT");
    let doc = PostDocument::new_from_string("<a/>", PostDocumentOptions::default()).expect("<a/>");
    let out = xslt.process(doc, vec![]).expect("transform");
    out[0].to_xml_string()
  }

  /// #806: a `--stylesheet` path naming a file on disk is that file, even when its basename is
  /// one of the embedded engine sheets; so is an engine-named sibling a user sheet imports.
  #[test]
  fn a_stylesheet_on_disk_wins_over_the_embedded_copy() {
    let dir = tempfile::tempdir().expect("tempdir");
    let html5 = dir.path().join("LaTeXML-html5.xsl");
    std::fs::write(&html5, marker_xsl("LOCAL-HTML5")).unwrap();
    assert!(apply(&html5).contains("<out>LOCAL-HTML5</out>"));

    let common = dir.path().join("LaTeXML-common.xsl");
    std::fs::write(&common, marker_xsl("LOCAL-COMMON")).unwrap();
    let mine = dir.path().join("mine.xsl");
    std::fs::write(
      &mine,
      r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:import href="LaTeXML-common.xsl"/>
</xsl:stylesheet>
"#,
    )
    .unwrap();
    assert!(apply(&mine).contains("<out>LOCAL-COMMON</out>"));
  }

  /// #806: a user's sheet in a directory whose name needs escaping still imports its sibling from
  /// disk; an absolute or `file:` URL names the file, a relative or bare engine name never does
  /// (the default stylesheet's imports cannot be replaced by a copy in the cwd).
  #[test]
  fn only_a_named_file_is_read_from_disk() {
    let dir = tempfile::tempdir().expect("tempdir");
    let spaced = dir.path().join("a b");
    std::fs::create_dir(&spaced).unwrap();
    let common = spaced.join("LaTeXML-common.xsl");
    std::fs::write(&common, marker_xsl("SPACED-COMMON")).unwrap();
    let mine = spaced.join("mine.xsl");
    std::fs::write(
      &mine,
      r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:import href="LaTeXML-common.xsl"/>
</xsl:stylesheet>
"#,
    )
    .unwrap();
    assert!(apply(&mine).contains("<out>SPACED-COMMON</out>"));

    // A path as a `file:` URL's path: `/`-separated and rooted, `/C:/…` on Windows (`file:///C:/…`).
    let file_url_path = |path: &std::path::Path| {
      let path = path.to_str().unwrap().replace('\\', "/");
      if path.starts_with('/') {
        path
      } else {
        format!("/{path}")
      }
    };
    let abs = common.to_str().unwrap();
    let escaped = file_url_path(&common).replace(' ', "%20");
    for url in [
      abs.to_string(),
      format!("file://{escaped}"),
      format!("file://localhost{escaped}"),
      format!("file:{escaped}"),
    ] {
      assert!(super::embedded_xslt::resolve(&url).is_none(), "{url}");
    }
    // A literal `%` in a plain path is not an escape: the user's engine-named sheet and its sibling.
    for name in ["100%", "%41"] {
      let pct = dir.path().join(name);
      std::fs::create_dir(&pct).unwrap();
      let html5 = pct.join("LaTeXML-html5.xsl");
      std::fs::write(&html5, marker_xsl("PCT-HTML5")).unwrap();
      assert!(apply(&html5).contains("<out>PCT-HTML5</out>"), "{name}");
      std::fs::write(pct.join("LaTeXML-common.xsl"), marker_xsl("PCT-COMMON")).unwrap();
      std::fs::copy(&mine, pct.join("mine.xsl")).unwrap();
      assert!(
        apply(&pct.join("mine.xsl")).contains("<out>PCT-COMMON</out>"),
        "{name}"
      );
      // In a `file:` URL the `%` is escaped.
      let url = format!("file://{}", file_url_path(&html5).replace('%', "%25"));
      // (`Path` equality is by component: Windows' `C:/…` is `C:\…`.)
      assert_eq!(super::embedded_xslt::disk_path(&url), Some(html5), "{url}");
    }
    // A host other than localhost is a UNC share, which only Windows paths can name (the mapping
    // alone: a share is no file of this host).
    let unc = "file://server/share/a%20b/LaTeXML-common.xsl";
    assert_eq!(
      super::embedded_xslt::url_path(unc),
      cfg!(windows).then(|| std::path::PathBuf::from("//server/share/a b/LaTeXML-common.xsl")),
      "{unc}"
    );
    // Relative to this crate's directory, where the engine's own sources sit.
    for url in [
      "resources/XSLT/LaTeXML-all-xhtml.xsl",
      "embed:///LaTeXML-html5.xsl",
      "urn:x-LaTeXML:XSLT:LaTeXML-html5.xsl",
    ] {
      assert!(super::embedded_xslt::resolve(url).is_some(), "{url}");
    }
  }
}

/// Resource type information.
struct ResourceInfo {
  extension: &'static str,
  subdir:    &'static str,
}

const RESOURCE_CSS: ResourceInfo = ResourceInfo {
  extension: "css",
  subdir:    "resources/CSS",
};
const RESOURCE_JS: ResourceInfo = ResourceInfo {
  extension: "js",
  subdir:    "resources/javascript",
};

/// XSLT post-processor: applies a stylesheet transformation.
///
/// Port of `LaTeXML::Post::XSLT`.
pub struct XSLT {
  name:               String,
  /// Path to the XSLT stylesheet.
  stylesheet_path:    Option<String>,
  /// Parameters to pass to the XSLT stylesheet.
  parameters:         HashMap<String, String>,
  /// Whether to remove resource requests (CSS/JS not copied), a binding's remote style sheet kept (OD #1249).
  no_resources:       bool,
  /// Resource directory for copied resources.
  resource_directory: Option<String>,
  /// Search paths for finding resources.
  searchpaths:        Vec<String>,
  /// Whether a stand-in's twin becomes its `data-standin` attribute before the transform ([`standin_to_attribute`]).
  standin_attribute:  bool,
  /// The resources this processor already put in place, as (source, type, destination, whether its
  /// `@import`s were followed too): a split run asks for the same CSS/JS on every page, and the search
  /// (~35 `statx` a page) and the copy are made once per conversion (Nasser's 71,476-page document, #777
  /// FAQ).
  copied:             RefCell<HashSet<ResourceKey>>,
  /// The destinations whose user's own file of a bundled name was reported ([`note_kept`]).
  kept:               RefCell<HashSet<PathBuf>>,
}

/// A placed resource: (source, type, destination, `@import`s followed).
type ResourceKey = (String, Option<String>, String, bool);

std::thread_local! {
  static RESOURCE_COPIES: Cell<usize> = const { Cell::new(0) };
}

/// How many resource files this thread has copied or written into a destination (a test seam).
pub fn resource_copy_count() -> usize { RESOURCE_COPIES.get() }
fn note_resource_copy() { RESOURCE_COPIES.set(RESOURCE_COPIES.get() + 1); }

impl XSLT {
  /// A stylesheet that is not named or not found is an `Err` whose reason the caller reports (Perl's two Errors,
  /// XSLT.pm:36 and :42): without it there is no page, so there it is the run's Fatal.
  pub fn new(
    stylesheet: &str,
    parameters: HashMap<String, String>,
    no_resources: bool,
    resource_directory: Option<String>,
    searchpaths: Vec<String>,
  ) -> Result<Self, PostError> {
    if stylesheet.is_empty() {
      return Err(PostError::Processing(
        "No stylesheet specified!".to_string(),
      ));
    }

    // Find the stylesheet file
    let stylesheet_path = find_stylesheet(stylesheet, &searchpaths)?;

    // The html5 sheets turn a `data:` attribute into `data-*` (LaTeXML-common.xsl `USE_DATA_ATTRIBUTES`); epub
    // (USE_HTML5 too) keeps the twin as text, as it links no remote style sheet (OD #1249).
    let sheet = stylesheet
      .rsplit(['/', '\\', ':'])
      .next()
      .unwrap_or(stylesheet);
    let standin_attribute = matches!(sheet, "LaTeXML-html5.xsl" | "LaTeXML-xhtml5.xsl");
    Ok(XSLT {
      name: format!(
        "XSLT[using {}]",
        stylesheet
          .strip_prefix(embedded_xslt::URL_PREFIX)
          .unwrap_or(stylesheet)
      ),
      stylesheet_path: Some(stylesheet_path),
      parameters,
      no_resources,
      resource_directory,
      searchpaths,
      standin_attribute,
      copied: RefCell::default(),
      kept: RefCell::default(),
    })
  }

  /// Copy a resource file and return the path relative to the destination.
  ///
  /// Port of `XSLT::copyResource`.
  fn copy_resource(&self, doc: &PostDocument, src: &str, resource_type: Option<&str>) -> String {
    self.copy_resource_following(doc, src, resource_type, None)
  }

  /// [`copy_resource`](Self::copy_resource), and with `imports` (the `--css` route) also the copied CSS's local
  /// `@import` chain (beyond Perl, [`copy_css_imports`]); `imports` dedups across one parameter's entries.
  fn copy_resource_following(
    &self,
    doc: &PostDocument,
    src: &str,
    resource_type: Option<&str>,
    imports: Option<&mut HashSet<PathBuf>>,
  ) -> String {
    // If it's a URL, return as-is
    if is_remote(src) {
      return src.to_string();
    }

    let info = match resource_type {
      Some("text/css") => Some(&RESOURCE_CSS),
      Some("text/javascript") => Some(&RESOURCE_JS),
      _ => None,
    };

    // Try to find the file
    let search_paths: Vec<&str> = doc
      .get_search_paths()
      .iter()
      .chain(self.searchpaths.iter())
      .map(String::as_str)
      .collect();

    let basename = Path::new(src)
      .file_name()
      .and_then(|f| f.to_str())
      .unwrap_or(src);

    // The path (relative to the destination base) the resource is copied to.
    // Perl `copyResource`: with a `resource_directory`, flatten into it; otherwise
    // PRESERVE the src's path relative to the source directory — provided it stays
    // BELOW the destination (a plain relative path, not escaping via `../` or
    // absolute), else flatten to the basename. So `subdir/foo.css` lands at
    // `<dest>/subdir/foo.css`, matching the `<link>`/`<script>` href, instead of a
    // flattened `foo.css` the tag can no longer resolve (#662).
    let rel_dest: String = if self.resource_directory.is_some() {
      basename.to_string()
    } else {
      let relpath = pathname::relative(src, doc.get_source_directory());
      if relpath.starts_with("../") || Path::new(&relpath).is_absolute() {
        basename.to_string()
      } else {
        relpath
      }
    };

    // Determine destination once — same logic regardless of whether
    // the resource ends up on disk or comes from the embedded table.
    // `root` is the directory it is built on, which the copy and its `@import` copies stay in.
    let (root, dest) = if let Some(ref rd) = self.resource_directory {
      if let Some(site_dir) = doc.get_site_directory() {
        (site_dir, format!("{}/{}/{}", site_dir, rd, rel_dest))
      } else {
        (rd.as_str(), format!("{}/{}", rd, rel_dest))
      }
    } else if let Some(base) = doc
      .get_site_directory()
      .or_else(|| doc.get_destination_directory())
    {
      (base, format!("{}/{}", base, rel_dest))
    } else {
      (".", rel_dest)
    };
    let ensure_parent = |dest: &str| {
      if let Some(parent) = Path::new(dest).parent() {
        let _ = fs::create_dir_all(parent);
      }
    };
    let follows = imports.is_some() && info.is_some_and(|i| i.extension == "css");
    let mut key = (
      src.to_string(),
      resource_type.map(str::to_string),
      dest.clone(),
      true,
    );
    // A copy whose imports were followed also serves a request that does not follow them.
    let done = self.copied.borrow().contains(&key) || {
      key.3 = follows;
      self.copied.borrow().contains(&key)
    };
    if done {
      return relative_to_destination(doc, dest);
    }
    // A symbolic link in the destination would carry the copy out of it (OXIDIZED_DESIGN_DIVERGENCES #1166).
    if pathname::is_contained_resolved(&dest, root).is_none() {
      Warn!(
        "unexpected",
        src,
        "{} would be copied to {} outside {}; not copied",
        src,
        dest,
        root
      );
      return src.to_string();
    }
    // A failed write (of the file or of an `@import`) warns and is retried on the next page, as before.
    let mut placed = true;

    match find_resource_file(src, info, &search_paths) {
      Some((path, found_under)) => {
        if bundled_by_name(src).is_some() {
          note_kept(&self.kept, src, Path::new(&path), Path::new(&dest));
        }
        if crate::writer::is_destination(Path::new(&path), Path::new(&dest)) {
          // The search-path match IS the destination: it is used as-is (Perl skips the copy, XSLT.pm:118).
        } else {
          ensure_parent(&dest);
          note_resource_copy();
          if let Err(e) = crate::writer::copy_atomic(Path::new(&path), Path::new(&dest)) {
            placed = false;
            Warn!("I/O", dest, "Couldn't copy {} to {}: {}", path, dest, e);
          }
        }
        if let Some(seen) = imports
          && follows
        {
          placed &= copy_css_imports(
            Path::new(&path),
            Path::new(&dest),
            &Roots {
              dest:         root,
              source:       &found_under,
              search_paths: &search_paths,
              kept:         &self.kept,
            },
            seen,
          );
        }
      },
      None => {
        // Not on disk — try the embedded table: CSS/JS assets baked into the binary.
        if let Some(bytes) = embedded_resources::bundled(src, basename) {
          placed = place_bundled(basename, bytes, Path::new(&dest), &self.kept);
        } else if src == embedded_resources::AR5IV_CSS_NAME {
          // The bare name only: a path the user wrote that is missing gets the plain message below.
          Warn!(
            "missing_file",
            src,
            "{} is bundled only in release builds; pass a path to a local copy",
            src
          );
          return src.to_string();
        } else {
          Warn!(
            "missing_file",
            src,
            "Couldn't find resource file {} in paths {:?}",
            src,
            search_paths
          );
          return src.to_string();
        }
      },
    }
    if placed {
      self.copied.borrow_mut().insert(key);
    }
    relative_to_destination(doc, dest)
  }

  /// The `CSS`/`JAVASCRIPT`/`ICON` stylesheet parameter (a `"a|b|c"` quoted pipe-list) with each entry copied
  /// and replaced by the path `copy_resource` returns (Perl `XSLT::process` L71-78). This runs regardless of
  /// `no_resources`: `--nodefaultresources` drops only `<ltx:resource>` nodes (Perl L62-78, OD #1249).
  fn copy_param_resources(
    &self,
    doc: &PostDocument,
    value: &str,
    resource_type: Option<&str>,
  ) -> String {
    if doc
      .get_site_directory()
      .or_else(|| doc.get_destination_directory())
      .is_none()
    {
      return value.to_string();
    }
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let entries: Vec<String> = value
      .trim_matches('"')
      .split('|')
      .map(str::trim)
      .filter(|entry| !entry.is_empty())
      .map(|entry| self.copy_resource_following(doc, entry, resource_type, Some(&mut seen)))
      .collect();
    format!("\"{}\"", entries.join("|"))
  }
}

/// Perl `pathname_relative($dest, $doc->getDestinationDirectory)`: `../x.css` from a split sub-page.
fn relative_to_destination(doc: &PostDocument, dest: String) -> String {
  if let Some(dest_dir) = doc.get_destination_directory() {
    pathname::relative(&pathname::absolute(&dest), &pathname::absolute(dest_dir))
  } else {
    dest
  }
}

/// One Info a run for `file`, the user's own under the bundled `name`, used for `dest` in place of the binary's (OD #1165).
fn note_kept(kept: &RefCell<HashSet<PathBuf>>, name: &str, file: &Path, dest: &Path) {
  if kept.borrow_mut().insert(dest.to_path_buf()) {
    Info!(
      "resource",
      name,
      "{} is not a bundled {} of this or an earlier release and is used as it is; delete it to get the bundled one (or \
       see --css, --path and --nodefaultresources)",
      file.display(),
      name
    );
  }
}

/// Whether `path`, found under a bundled name, holds this binary's `bytes` or an earlier release's: ours, not the user's.
fn is_ours(path: &Path, bytes: &[u8]) -> bool {
  use crate::writer::Held;
  fs::read(path).is_ok_and(|existing| {
    matches!(
      crate::writer::held_bytes(&existing, bytes),
      Held::Current | Held::Earlier
    )
  })
}

/// Write the bundled `name` to `dest` where it is missing, empty or an earlier release's copy; identical bytes are left
/// alone and a user's file is kept, with an Info (OD #1165). False when the write failed (warned).
fn place_bundled(name: &str, bytes: &[u8], dest: &Path, kept: &RefCell<HashSet<PathBuf>>) -> bool {
  use crate::writer::Held;
  match crate::writer::held(dest, bytes) {
    Held::Current => return true,
    Held::Users => {
      note_kept(kept, name, dest, dest);
      return true;
    },
    Held::Nothing | Held::Earlier => {},
  }
  // A link a confined conversion may not follow cannot be judged: replaced like any other, and said (OD #1183).
  if dest.is_symlink() && !pathname::read_allowed(&dest.to_string_lossy()) {
    Info!(
      "resource",
      name,
      "{} is a link whose target may not be read here; it is replaced by the bundled {}",
      dest.display(),
      name
    );
  }
  if let Some(parent) = dest.parent() {
    let _ = fs::create_dir_all(parent);
  }
  note_resource_copy();
  if let Err(e) = crate::writer::write_atomic(dest, bytes) {
    let dest = dest.display();
    Warn!(
      "I/O",
      dest,
      "Couldn't write embedded resource {} to {}: {}",
      name,
      dest,
      e
    );
    return false;
  }
  true
}

/// The directories a stylesheet's `@import` copies stay in: `dest`, the one it was copied under, and `source`, the
/// one [`find_resource_file`] found it under; `search_paths` are where a bundled sheet it imports is looked for, and
/// `kept` the user's files already reported.
struct Roots<'a> {
  dest:         &'a str,
  source:       &'a str,
  search_paths: &'a [&'a str],
  kept:         &'a RefCell<HashSet<PathBuf>>,
}

/// Extract the targets of CSS `@import` rules from stylesheet source.
///
/// Block comments are stripped first (so a commented-out `@import` is ignored),
/// then the common forms are matched: `@import "x.css";`, `@import url("x");`,
/// `@import url('x');`, and bare `@import url(x);`, each with an optional
/// trailing `layer(...)` / media / `supports(...)` tail (only the URL token is
/// captured). One target per `@import` (CSS allows a single URL per rule).
fn parse_css_imports(css: &str) -> Vec<String> {
  static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());
  static IMPORT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)@import\s+(?:url\(\s*)?["']?([^"')\s;]+)"#).unwrap());
  let stripped = COMMENT.replace_all(css, "");
  IMPORT
    .captures_iter(&stripped)
    .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
    .collect()
}

/// After a CSS file is copied from `src` to `dest`, recursively copy the LOCAL
/// resources it `@import`s, preserving each import's relative subpath so the
/// cascade still resolves at the destination.
///
/// BEYOND PERL: `copyResource` copies only the named file. ar5iv-style
/// stylesheets split themselves across `@import url("./layer/part.css")`
/// sub-files; without following those, the copied top-level CSS renders
/// unstyled. Each target is resolved relative to the importing file — for both
/// the on-disk source and the destination, so the same relative path is
/// recreated under the destination — copied, and (if itself a `.css`) recursed
/// into. Remote (`http(s)://`, `//`, `data:`, any `scheme://`) and absolute
/// (`/…`) targets are left untouched. Each target is named as its URL resolves (`a/../b` is `b`), and one whose
/// copy would land outside `roots.dest` or whose source resolves outside `roots.source`, a symbolic link followed on
/// either side, is neither read nor written, with a Warning (OXIDIZED_DESIGN_DIVERGENCES #1166). `seen` (keyed on
/// the absolute source path) guards against import cycles and redundant copies. Returns false when an import target
/// was missing or could not be copied (each warned), so the caller retries it on the next page.
///
/// A bundled sheet imported by its bare name, missing, empty or a release's own copy beside the importing one, is found
/// as the page's own link to it is ([`find_resource_file`], then the embedded table, OD #1165).
fn copy_css_imports(src: &Path, dest: &Path, roots: &Roots, seen: &mut HashSet<PathBuf>) -> bool {
  let content = match fs::read_to_string(src) {
    Ok(c) => c,
    Err(_) => return true,
  };
  let (Some(src_dir), Some(dest_dir)) = (src.parent(), dest.parent()) else {
    return true;
  };
  let mut placed = true;
  for target in parse_css_imports(&content) {
    let t = target.trim();
    // Skip remote / non-copyable targets — only local relative paths are ours.
    if t.is_empty()
      || t.starts_with('/')
      || t.starts_with("//")
      || t.starts_with("data:")
      || t.contains("://")
    {
      continue;
    }
    let lexical = |dir: &Path| PathBuf::from(pathname::absolute(&dir.join(t).to_string_lossy()));
    let import_src = lexical(src_dir);
    let import_dest = lexical(dest_dir);
    // (confined, a name that leads elsewhere by its spelling is dropped before its links are followed)
    if pathname::leaves_by_name(&import_dest.to_string_lossy(), roots.dest)
      || pathname::is_contained_resolved(&import_dest.to_string_lossy(), roots.dest).is_none()
    {
      Warn!(
        "unexpected",
        t,
        "@import {} in {} would be copied outside {}; not copied",
        t,
        src.display(),
        roots.dest
      );
      continue;
    }
    if pathname::leaves_by_name(&import_src.to_string_lossy(), roots.source)
      || !resolves_inside(&import_src, roots.source)
    {
      Warn!(
        "unexpected",
        t,
        "@import {} in {} resolves outside {}; not copied",
        t,
        src.display(),
        roots.source
      );
      continue;
    }
    // Skip if already handled (shared import or cycle).
    if !seen.insert(import_src.clone()) {
      continue;
    }
    let name = t.strip_prefix("./").unwrap_or(t);
    let (mut import_src, mut source) = (import_src, roots.source.to_string());
    let bundled = bundled_by_name(name);
    if let Some(bytes) = bundled
      && (fs::metadata(&import_src).map_or(true, |m| m.len() == 0) || is_ours(&import_src, bytes))
    {
      let Some((path, found_under)) =
        find_resource_file(name, Some(&RESOURCE_CSS), roots.search_paths)
      else {
        placed &= place_bundled(name, bytes, &import_dest, roots.kept);
        continue;
      };
      (import_src, source) = (PathBuf::from(pathname::absolute(&path)), found_under);
    }
    if !import_src.is_file() {
      Warn!(
        "missing_file",
        t,
        "Couldn't find @import target {} referenced by {}",
        t,
        src.display()
      );
      placed = false;
      continue;
    }
    if bundled.is_some() {
      note_kept(roots.kept, name, &import_src, &import_dest);
    }
    if !crate::writer::is_destination(&import_src, &import_dest) {
      if let Some(parent) = import_dest.parent() {
        let _ = fs::create_dir_all(parent);
      }
      if let Err(e) = crate::writer::copy_atomic(&import_src, &import_dest) {
        Warn!(
          "I/O",
          t,
          "Couldn't copy @import {} to {}: {}",
          import_src.display(),
          import_dest.display(),
          e
        );
        placed = false;
        continue;
      }
    }
    // Recurse into nested CSS imports only (not imported fonts/images).
    if import_src
      .extension()
      .and_then(|e| e.to_str())
      .is_some_and(|e| e.eq_ignore_ascii_case("css"))
    {
      let roots = Roots { source: &source, ..*roots };
      placed &= copy_css_imports(&import_src, &import_dest, &roots, seen);
    }
  }
  placed
}

/// Firefox's HTML parser never leaves a table cell once a `<table>` ends inside an `<svg>` or `<math>` of it; the end tag
/// of a `<template>` at the cell's end resets it (OXIDIZED_DESIGN_DIVERGENCES #1581). XHTML has namespaces, so no name
/// matches there. Witnesses: 2003.02320 (Table 4), 2202.05701, 0706.0907, 1403.6291, 0909.1923.
fn close_cells_for_gecko(page: &mut PostDocument) {
  for mut cell in page.findnodes(
    "//table/ancestor::*[self::svg or self::math][1]/ancestor::*[self::td or self::th][1]",
  ) {
    if let Ok(mut mark) = Node::new("template", None, page.get_document()) {
      let _ = cell.add_child(&mut mark);
    }
  }
}

/// LaTeXML's `data:` namespace, whose attributes the html5 sheets copy as `data-*` (LaTeXML-common.xsl
/// copy-attribute).
const DATA_NS: &str = "http://dlmf.nist.gov/LaTeXML/data";

/// A stand-in (class token `ltx_standin`, whatever element an icon's text collapsed into) gives its own text to
/// `data:standin`, which the html5 sheets write as `data-standin` and LaTeXML.css draws with a zero-specificity
/// `::before`, so a style sheet drawing the element itself (Font Awesome) wins (DG 2026-12-05, OD #1249). Done here,
/// once per stand-in, so the transform pays no per-node test.
fn standin_to_attribute(doc: &mut PostDocument) {
  let owners = doc.findnodes("//*[contains(@class,'ltx_standin')]");
  if owners.is_empty() {
    return;
  }
  let Some(mut root) = doc.get_document_element() else {
    return;
  };
  // Fail-safe: with no `data` prefix to write under, every twin stays as text.
  let Some(ns) = root
    .get_namespace_declarations()
    .into_iter()
    .find(|ns| ns.get_prefix() == "data" && ns.get_href() == DATA_NS)
    .or_else(|| Namespace::new("data", DATA_NS, &mut root).ok())
  else {
    return;
  };
  for mut owner in owners {
    if !owner
      .get_attribute("class")
      .is_some_and(|class| class.split_whitespace().any(|c| c == "ltx_standin"))
    {
      continue;
    }
    let texts: Vec<Node> = owner
      .get_child_nodes()
      .into_iter()
      .filter(|child| child.get_type() == Some(NodeType::TextNode))
      .collect();
    let twin: String = texts.iter().map(Node::get_content).collect();
    if twin.is_empty() || owner.set_attribute_ns("standin", &twin, &ns).is_err() {
      continue;
    }
    for mut text in texts {
      text.unlink_node();
      doc.discard_subtree(text);
    }
  }
}

impl Processor for XSLT {
  fn get_name(&self) -> &str { &self.name }

  fn process(&mut self, mut doc: PostDocument, _nodes: Vec<Node>) -> ProcessResult {
    let stylesheet_path = match &self.stylesheet_path {
      Some(p) => p.clone(),
      None => return Ok(vec![doc]),
    };

    Info!(
      "xslt",
      "stylesheet",
      "Applying XSLT stylesheet: {}",
      stylesheet_path
    );

    // Handle resource elements first (before transformation removes them)
    let resource_nodes = doc.findnodes("//ltx:resource[@src]");
    if self.no_resources {
      // Perl L64-65 removes every resource node. Kept (DG rulings 2026-12-05, OD #1249): a remote style sheet a compiled
      // binding required, which ar5iv.sty's rewrite keeps for the ar5iv profile (no default resources); never one the
      // document asked for, nor a remote script.
      for mut node in resource_nodes {
        let keep = node.get_attribute("type").as_deref() == Some("text/css")
          && node.get_attribute("src").is_some_and(|src| is_remote(&src))
          && node.get_attribute("class").is_some_and(|class| {
            class
              .split_whitespace()
              .any(|c| c == BINDING_RESOURCE_CLASS)
          });
        if !keep {
          node.unlink_node();
        }
      }
    } else {
      for node in &resource_nodes {
        if let Some(src) = node.get_attribute("src") {
          let resource_type = node.get_attribute("type");
          let path = self.copy_resource(&doc, &src, resource_type.as_deref());
          // Perl XSLT.pm:70 — rewrite `@src` to where the file was actually copied,
          // so the `<link>`/`<script>` the stylesheet emits resolves (#662). Node is
          // a shared handle, so mutating the clone edits the real node.
          if path != src {
            node.clone().set_attribute("src", &path).ok();
          }
        }
      }
    }

    if self.standin_attribute {
      standin_to_attribute(&mut doc);
    }

    // Perl XSLT.pm:71-78: the --css/--javascript/icon params carry where copyResource put each file, relative
    // to this page (`../x.css` from a split sub-page).
    let mut per_doc_params = self.parameters.clone();
    for (key, resource_type) in [
      ("CSS", Some("text/css")),
      ("JAVASCRIPT", Some("text/javascript")),
      ("ICON", None),
    ] {
      if let Some(value) = self.parameters.get(key) {
        // (the operator's --css/--javascript/--icon files: read on its behalf, never confined, OD #1183)
        let copied = pathname::own_behalf(|| self.copy_param_resources(&doc, value, resource_type));
        per_doc_params.insert(key.to_string(), copied);
      }
    }

    // Serialize the entire libxslt-touching critical section process-wide.
    // libxslt/libxml2 keep NON-thread-safe process-global state — the input-
    // callback + EXSLT registries, the generic error context, and the
    // namespace-internalisation / dictionary caches that `xsltApplyStylesheet
    // User` and stylesheet parsing mutate (the hidden mutation this file's
    // per-thread-cache note already anticipates). Two conversion threads
    // transforming concurrently DEADLOCK on that state: witnessed as the
    // `52_source_map` XSLT tests hanging forever on a futex under
    // `cargo test --tests` (all threads `futex_do_wait`, 0% CPU). The thread-
    // local stylesheet cache below removes cross-thread *cache* sharing but not
    // this shared C-library state, so a process-global lock is required for
    // correctness. Cost: NONE in production — the CLI and the cortex fleet run
    // one conversion per process (single thread), so this is never contended;
    // only the multi-threaded test harness (or a hypothetical in-process pool)
    // ever serializes here. Poison-tolerant: a transform that panicked while
    // holding the lock didn't corrupt anything we read, so recover the guard.
    static XSLT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _xslt_guard = XSLT_LOCK
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner());

    // Register EXSLT extension functions (str:tokenize, math:*, etc.)
    // used by LaTeXML stylesheets. Safe-wrapped upstream in
    // rust-libxslt — `register_exslt()` is Once-guarded.
    libxslt::register_exslt();

    // Faithful port of Perl `XML::LibXSLT->max_depth(1000)`
    // (LaTeXML::Post::XSLT.pm L48): cap libxslt's template-recursion depth.
    // libxslt's compiled-in default is 3000; lowering to Perl's 1000 makes a
    // runaway / deeply-recursive stylesheet apply ABORT gracefully (matching
    // Perl) instead of growing the C call stack until SIGSEGV/OOM on
    // pathological input. `xsltMaxDepth` is a process-global libxslt static
    // read when each transform context is created, so setting it once is
    // sufficient. See docs/performance/STABILITY_WITNESSES.md (Cluster A, hypothesis 3).
    set_xslt_max_depth();

    // Hand the source tree to libxslt WITHOUT a deep copy. `transform()`
    // takes its `Document` by value (the moved handle's Drop would free the
    // tree), so earlier code `dup()`'d (xmlCopyDoc — a full deep copy) to keep
    // this PostDocument's own tree alive. On a large-math document the DOM is
    // multi-GB, and that deep copy TRANSIENTLY DOUBLES peak RSS during the
    // transform — the dominant driver of post-processing OOM on the canvas
    // sweep (docs/performance/STABILITY_WITNESSES.md, Cluster A / hypothesis 1).
    //
    // `libxml::Document` is `Rc<RefCell<_Document>>` and the underlying
    // `xmlDoc` is freed only when the LAST handle drops, so an Rc `clone()`
    // (a refcount bump, no copy) is the right tool: libxslt reads the shared
    // tree to build a SEPARATE result tree (`xsltApplyStylesheetUser` does not
    // free its source), the moved clone's Drop just decrements the count, and
    // `doc`'s own handle (dropped at function end) performs the single real
    // free. After this point we read only `doc`'s string metadata, and on a
    // failure its depth (`element_depth`, read-only nodes), so libxslt mutating
    // the shared source while applying is harmless. This mirrors Perl, which passes
    // `$doc->getDocument` straight to `transform` with no pre-copy
    // (LaTeXML::Post::XSLT.pm L79).
    let transform_doc = doc.get_document().clone();

    let params: Vec<(&str, &str)> = per_doc_params
      .iter()
      .map(|(k, v)| (k.as_str(), v.as_str()))
      .collect();

    // Apply the transformation. The parsed `Stylesheet` lives in a
    // per-thread cache (`with_cached_stylesheet`) — `libxslt::parser::
    // parse_file` runs once per (thread, stylesheet path) instead of
    // once per conversion. The cache is thread-local, not shared, so
    // we don't lean on libxslt's undocumented thread-safety (mirroring
    // the caution that resolved KWARC/rust-libxslt issue #6).
    let result_doc = with_cached_stylesheet(&stylesheet_path, |stylesheet| {
      stylesheet
        .transform(transform_doc, params)
        .map_err(|e| {
          // (libxslt's own message goes to stderr only: row XSLTMESSAGELOST)
          let depth = doc.get_document().get_root_readonly().map_or(0, element_depth);
          PostError::Processing(format!(
            "XSLT transformation failed: {e} (the tree's elements nest {depth} deep; libxslt stops a transformation \
             at {XSLT_MAX_DEPTH} nested steps, several to an element)"
          ))
        })
    })?;
    // Transform done — the libxslt-global critical section is over. Release the
    // lock BEFORE wrapping the result: `result_doc` is the transform's fresh,
    // unshared output tree, so building the `PostDocument` around it touches no
    // shared libxslt/libxml2 state. Narrowing the hold keeps a hypothetical
    // in-process pool serialized only over the actual transform, not the cheap
    // wrapping. (No effect on the one-conversion-per-process production path,
    // where the lock is never contended anyway.)
    drop(_xslt_guard);

    // XSLT returns a libxml `Document` directly — wrap it into a
    // PostDocument without the serialize → reparse roundtrip the
    // earlier code did. Saves ~10-30 ms on a typical mid-size paper
    // (XML serialize + libxml2 reparse of ~100-500 KB markup).
    if result_doc.get_root_element().is_none() {
      return Err(PostError::Processing(
        "XSLT produced empty output".to_string(),
      ));
    }

    let mut result_doc = PostDocument::new_transformed(result_doc, PostDocumentOptions {
      destination: doc.destination.clone(),
      destination_directory: doc.destination_directory.clone(),
      site_directory: doc.site_directory.clone(),
      source: doc.source.clone(),
      source_directory: doc.source_directory.clone(),
      searchpaths: Some(doc.searchpaths.clone()),
      ..PostDocumentOptions::default()
    });
    close_cells_for_gecko(&mut result_doc);

    Ok(vec![result_doc])
  }
}

// ======================================================================
// Per-thread cache of parsed stylesheets.
//
// `libxslt::parser::parse_file` reads the .xsl from disk and compiles
// it. For LaTeXML-html5.xsl that's ~5–10 ms including its xsl:imports.
// On a single CLI run that's once per process — fine. On a daemon-mode
// `cortex_worker` chewing through 10 000 papers from a thread pool of
// 8 workers, naive code re-parses once per paper. With this cache,
// each worker thread parses each unique stylesheet path *once* and
// reuses the compiled artefact for the rest of its lifetime.
//
// ## Why thread-local (and not process-wide + Arc/Mutex)?
//
// libxslt is not documented as thread-safe. `xsltApplyStylesheetUser`
// is not audited to be read-only on the stylesheet — it may write
// back into namespace-internalisation caches, error context fields,
// or other internal state. This is the same kind of hidden mutation
// that issue KWARC/rust-libxslt#6 punctured for the input `Document`
// (libxslt silently mutates docs during whitespace stripping). A
// process-wide cache shared across worker threads via `Arc` would
// either need a `Mutex` (serialising transforms — defeats the
// throughput benefit) or rely on libxslt's undocumented thread-safety
// (the same bet that #6 retired).
//
// Thread-local keeps the safety story simple: each thread owns its
// own `Stylesheet` for its lifetime, no cross-thread sharing, and the
// `&mut Stylesheet` requirement is satisfied by `RefCell::borrow_mut`.
// Worst case: 8 worker threads × 1 parse per unique stylesheet =
// 8 parses per process, instead of N parses per N papers.

fn cache_key(path: &str) -> String {
  // Embedded virtual URLs never exist on the filesystem; skip `fs::canonicalize`
  // to avoid failing `statx`/`readlink` syscalls on every page of a large split.
  if path.starts_with(embedded_xslt::URL_PREFIX) {
    return path.to_string();
  }
  // Canonicalise so `./resources/XSLT/foo.xsl` and
  // `/abs/.../resources/XSLT/foo.xsl` hit the same entry. Falls back
  // to the raw path on canonicalisation failure (the file might not
  // exist yet — let parse_file emit its own error in that case).
  fs::canonicalize(path)
    .map(|p| p.to_string_lossy().into_owned())
    .unwrap_or_else(|_| path.to_string())
}

thread_local! {
  static STYLESHEET_CACHE: RefCell<HashMap<String, libxslt::stylesheet::Stylesheet>> =
    RefCell::new(HashMap::default());
}

/// Borrow a `&mut Stylesheet` from the per-thread cache, parsing on
/// miss. The closure runs while the cache is mutably borrowed, so
/// nested calls (which the LaTeXML pipeline never makes) would
/// `RefCell::borrow_mut`-panic — a deliberate single-borrow contract.
fn with_cached_stylesheet<F, R>(path: &str, f: F) -> Result<R, PostError>
where F: FnOnce(&mut libxslt::stylesheet::Stylesheet) -> Result<R, PostError> {
  let key = cache_key(path);
  // A user `--stylesheet` (parsed from disk, below) may `xsl:import` the engine
  // by `urn:x-LaTeXML:XSLT:` — install the embedded-XSLT input callback for
  // every parse, not just the embed:/// fallback path (issue #292). Idempotent.
  embedded_xslt::install_callback_once();
  STYLESHEET_CACHE.with(|cache| {
    let mut map = cache.borrow_mut();
    if !map.contains_key(&key) {
      let parsed = if let Some(name) = path.strip_prefix(embedded_xslt::URL_PREFIX) {
        // `embed:///<name>` sentinel from `find_stylesheet`. Parse the
        // root stylesheet from the embedded byte table; libxslt's
        // `xsl:import` machinery will then re-enter our libxml2 input
        // callback for every referenced URL.
        let bytes = embedded_xslt::lookup(name).ok_or_else(|| {
          PostError::Processing(format!("Embedded XSLT stylesheet {} not found", name))
        })?;
        libxslt::parser::parse_bytes(bytes.to_vec(), path)
          .map_err(|e| PostError::Processing(format!("Failed to parse embedded XSLT: {}", e)))?
      } else {
        libxslt::parser::parse_file(path)
          .map_err(|e| PostError::Processing(format!("Failed to parse XSLT stylesheet: {}", e)))?
      };
      map.insert(key.clone(), parsed);
    }
    let entry = map
      .get_mut(&key)
      .expect("cache entry just inserted is missing");
    f(entry)
  })
}

// ======================================================================
// Embedded XSLT stylesheets — bundled at compile time for portable binary.
// When the resources/XSLT/ directory is not available on disk, these are
// extracted to a temp directory so libxslt can resolve xsl:import chains.

mod embedded_xslt {
  pub const FILES: &[(&str, &str)] = &[
    (
      "LaTeXML-html5.xsl",
      include_str!("../resources/XSLT/LaTeXML-html5.xsl"),
    ),
    (
      "LaTeXML-all-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-all-xhtml.xsl"),
    ),
    (
      "LaTeXML-bib-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-bib-xhtml.xsl"),
    ),
    (
      "LaTeXML-block-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-block-xhtml.xsl"),
    ),
    (
      "LaTeXML-common.xsl",
      include_str!("../resources/XSLT/LaTeXML-common.xsl"),
    ),
    (
      "LaTeXML-epub3.xsl",
      include_str!("../resources/XSLT/LaTeXML-epub3.xsl"),
    ),
    (
      "LaTeXML-html4.xsl",
      include_str!("../resources/XSLT/LaTeXML-html4.xsl"),
    ),
    (
      "LaTeXML-inline-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-inline-xhtml.xsl"),
    ),
    (
      "LaTeXML-jats.xsl",
      include_str!("../resources/XSLT/LaTeXML-jats.xsl"),
    ),
    (
      "LaTeXML-math-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-math-xhtml.xsl"),
    ),
    (
      "LaTeXML-meta-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-meta-xhtml.xsl"),
    ),
    (
      "LaTeXML-misc-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-misc-xhtml.xsl"),
    ),
    (
      "LaTeXML-para-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-para-xhtml.xsl"),
    ),
    (
      "LaTeXML-picture-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-picture-xhtml.xsl"),
    ),
    (
      "LaTeXML-structure-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-structure-xhtml.xsl"),
    ),
    (
      "LaTeXML-tabular-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-tabular-xhtml.xsl"),
    ),
    (
      "LaTeXML-tei.xsl",
      include_str!("../resources/XSLT/LaTeXML-tei.xsl"),
    ),
    (
      "LaTeXML-webpage-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-webpage-xhtml.xsl"),
    ),
    (
      "LaTeXML-xhtml5.xsl",
      include_str!("../resources/XSLT/LaTeXML-xhtml5.xsl"),
    ),
    (
      "LaTeXML-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-xhtml.xsl"),
    ),
  ];

  use std::sync::OnceLock;

  /// URL scheme through which our embedded stylesheets are served to
  /// libxslt. Any URL starting with this prefix is intercepted by the
  /// input callback we install in [`install_callback_once`] and
  /// resolved against the [`FILES`] table.
  pub const URL_PREFIX: &str = "embed:///";

  /// Look up the embedded XSLT bytes by basename, or `None` if the
  /// stylesheet is not bundled.
  pub fn lookup(name: &str) -> Option<&'static [u8]> {
    FILES
      .iter()
      .find_map(|(n, c)| (*n == name).then_some(c.as_bytes()))
  }

  /// Map any URL libxml2 hands us to an embedded XSLT file, or `None` if we
  /// don't serve it. We key purely on the **final path segment**, because a
  /// user `--stylesheet` imports the engine by the LaTeXML-canonical
  /// `urn:x-LaTeXML:XSLT:X` scheme (Perl resolves it via an XML catalog), and
  /// libxml2 versions then resolve that root's *relative* child imports
  /// differently against the opaque `urn:` base: Linux composes
  /// `urn:LaTeXML-all-xhtml.xsl`, macOS drops to a bare `LaTeXML-all-xhtml.xsl`
  /// (CI witness, issue #292). Keying on the basename resolves `embed:///X`,
  /// `urn:x-LaTeXML:XSLT:X`, `urn:X`, and bare `X` uniformly. Only our
  /// distinctive `LaTeXML-*.xsl` names are in [`FILES`], so a user's own
  /// relative import (a different basename) still loads from disk.
  ///
  /// An absolute path or `file:` URL naming a file on disk is that file (#806): only a stylesheet
  /// the user named is made absolute (`find_stylesheet`), so it and an engine-named sibling it
  /// imports load from disk as in Perl, while a relative or bare engine name never reads the cwd.
  pub fn resolve(url: &str) -> Option<&'static [u8]> {
    if disk_path(url).is_some() {
      return None;
    }
    let name = url.rsplit(['/', ':']).next().unwrap_or(url);
    lookup(name)
  }

  /// The file an absolute path or a `file:` URL names, when it exists (`url_path`).
  pub fn disk_path(url: &str) -> Option<std::path::PathBuf> {
    url_path(url).filter(|path| path.is_absolute() && path.is_file())
  }

  /// The path an absolute path or a `file:` URL (`file:///p`, `file://localhost/p`, `file:/p`,
  /// percent-encoded; `file://server/share/p` on Windows) names. A plain path is taken as written:
  /// its `%` is a character, not an escape (`/w/100%/LaTeXML-html5.xsl`).
  pub(super) fn url_path(url: &str) -> Option<std::path::PathBuf> {
    let path = match url.strip_prefix("file:") {
      None => url.to_string(),
      Some(rest) => {
        let path = match rest.strip_prefix("//") {
          Some(auth) => match auth.strip_prefix("localhost").unwrap_or(auth) {
            local if local.starts_with('/') => local,
            // `file://server/share/p` is the UNC path `//server/share/p`.
            _ if cfg!(windows) => rest,
            _ => return None,
          },
          None => rest,
        };
        let path = percent_decode(path)?;
        // `file:///C:/x` names `C:/x`.
        match path.strip_prefix('/') {
          Some(rest) if cfg!(windows) && rest.as_bytes().get(1) == Some(&b':') => rest.to_string(),
          _ => path,
        }
      },
    };
    Some(std::path::PathBuf::from(path))
  }

  fn percent_decode(s: &str) -> Option<String> {
    if !s.contains('%') {
      return Some(s.to_string());
    }
    let mut bytes = Vec::with_capacity(s.len());
    let mut it = s.bytes();
    while let Some(b) = it.next() {
      if b == b'%' {
        let hex = [it.next()?, it.next()?];
        bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
      } else {
        bytes.push(b);
      }
    }
    String::from_utf8(bytes).ok()
  }

  /// Install the libxml2 input callback that serves `embed:///`
  /// URLs from [`FILES`]. Called once per process; subsequent calls
  /// are no-ops. The callback fires whenever libxml2 itself opens a
  /// URL — including `xsl:import` / `xsl:include` resolution from
  /// inside `libxslt::parser::parse_bytes`. Result: every stylesheet
  /// (root + imports) is loaded from the binary's own `.rodata`
  /// section, no disk extraction required.
  pub fn install_callback_once() {
    static INSTALLED: OnceLock<()> = OnceLock::new();
    INSTALLED.get_or_init(|| {
      libxml::io::register_input_callback(
        // Serve any URL whose basename is one of our embedded engine files —
        // `embed:///X`, a user stylesheet's `urn:x-LaTeXML:XSLT:X`, and the
        // relative child imports libxml2 composes from it (`urn:X` on Linux, a
        // bare `X` on macOS). A non-engine basename, or a user-named file on disk (#806),
        // resolves to None, so the callback declines it and libxml2 loads it from disk (#292).
        |url| resolve(url).is_some(),
        |url| resolve(url).map(|s| s.to_vec()),
      );
    });
  }
}

// ======================================================================
// Embedded CSS / JavaScript resources — bundled at compile time so a
// single-binary distribution can serve them without an accompanying
// `resources/` tree on disk.
//
// Unlike XSLT (which libxslt needs as files on disk to resolve
// `xsl:import` chains), CSS and JS are pure leaf assets — the
// post-processor's job is to put a copy next to the output HTML so
// `<link rel="stylesheet">` resolves. We can write the embedded
// bytes straight to the destination directory, skipping the
// extract-to-temp-then-copy round-trip entirely.

mod embedded_resources {
  pub const CSS_FILES: &[(&str, &str)] = &[
    (
      "LaTeXML-blue.css",
      include_str!("../resources/CSS/LaTeXML-blue.css"),
    ),
    (
      "LaTeXML-epub.css",
      include_str!("../resources/CSS/LaTeXML-epub.css"),
    ),
    (
      "LaTeXML-marginpar.css",
      include_str!("../resources/CSS/LaTeXML-marginpar.css"),
    ),
    (
      "LaTeXML-navbar-left.css",
      include_str!("../resources/CSS/LaTeXML-navbar-left.css"),
    ),
    (
      "LaTeXML-navbar-right.css",
      include_str!("../resources/CSS/LaTeXML-navbar-right.css"),
    ),
    ("LaTeXML.css", include_str!("../resources/CSS/LaTeXML.css")),
    (
      "ltx-amsart.css",
      include_str!("../resources/CSS/ltx-amsart.css"),
    ),
    ("ltx-apj.css", include_str!("../resources/CSS/ltx-apj.css")),
    (
      "ltx-article.css",
      include_str!("../resources/CSS/ltx-article.css"),
    ),
    (
      "ltx-book.css",
      include_str!("../resources/CSS/ltx-book.css"),
    ),
    ("ltx-cv.css", include_str!("../resources/CSS/ltx-cv.css")),
    (
      "ltx-listings.css",
      include_str!("../resources/CSS/ltx-listings.css"),
    ),
    (
      "ltx-report.css",
      include_str!("../resources/CSS/ltx-report.css"),
    ),
    (
      "ltx-svjour.css",
      include_str!("../resources/CSS/ltx-svjour.css"),
    ),
    (
      "ltx-ulem.css",
      include_str!("../resources/CSS/ltx-ulem.css"),
    ),
    (
      "relaxng-schema-rustdoc-theme.css",
      include_str!("../resources/CSS/relaxng-schema-rustdoc-theme.css"),
    ),
  ];

  pub const JS_FILES: &[(&str, &str)] = &[
    (
      "LaTeXML-maybeMathjax.js",
      include_str!("../resources/javascript/LaTeXML-maybeMathjax.js"),
    ),
    (
      "relaxng-schema-rustdoc-theme.js",
      include_str!("../resources/javascript/relaxng-schema-rustdoc-theme.js"),
    ),
  ];

  // `AR5IV_CSS`: ar5iv-css's `dist/ar5iv.min.css`, embedded only where the release fetched it (latexml_post/build.rs).
  include!(concat!(env!("OUT_DIR"), "/embedded_ar5iv_css.rs"));

  /// The name `--css` requests the bundled ar5iv-css stylesheet by.
  pub const AR5IV_CSS_NAME: &str = "ar5iv.css";

  /// Return the embedded bytes for `basename` if it's one of the
  /// bundled CSS/JS assets, or `None` otherwise. Callers write the
  /// returned slice straight to the destination directory — no temp
  /// dir, no intermediate copy.
  pub fn lookup(basename: &str) -> Option<&'static [u8]> {
    CSS_FILES
      .iter()
      .chain(JS_FILES.iter())
      .find_map(|(n, c)| (*n == basename).then_some(c.as_bytes()))
  }

  /// [`lookup`] for the resource `src` names, plus the bundled `ar5iv.css` for exactly that bare name: a path the
  /// user wrote (`nosuch/ar5iv.css`) names their own file.
  pub fn bundled(src: &str, basename: &str) -> Option<&'static [u8]> {
    lookup(basename).or_else(|| {
      AR5IV_CSS
        .filter(|_| src == AR5IV_CSS_NAME)
        .map(str::as_bytes)
    })
  }
}

/// The `ar5iv.css` this build embeds (release builds; `tools/ar5iv-css.pin`), so `--css=ar5iv.css` needs no file.
pub fn ar5iv_css_bundled() -> Option<&'static str> { embedded_resources::AR5IV_CSS }

// ======================================================================
// File search helpers

/// The stylesheet a name resolves to: an `embed:///` name (the default for a format) is served from
/// the binary; a file the user named, found as given or under a search path, is made absolute, the
/// form [`embedded_xslt::resolve`] reads from disk with its imports (#806).
fn find_stylesheet(stylesheet: &str, searchpaths: &[String]) -> Result<String, PostError> {
  if let Some(name) = stylesheet.strip_prefix(embedded_xslt::URL_PREFIX)
    && embedded_xslt::lookup(name).is_some()
  {
    embedded_xslt::install_callback_once();
    return Ok(stylesheet.to_string());
  }
  if let Some(path) = embedded_xslt::disk_path(stylesheet) {
    return Ok(path.to_string_lossy().into_owned());
  }
  let candidates = std::iter::once(PathBuf::from(stylesheet))
    .chain(searchpaths.iter().map(|sp| Path::new(sp).join(stylesheet)));
  for candidate in candidates {
    if candidate.is_file() {
      let path = std::path::absolute(&candidate).unwrap_or(candidate);
      return Ok(path.to_string_lossy().into_owned());
    }
  }
  // 3. Fallback: serve from the embedded table via the libxml2 input callback. We return an
  //    `embed:///<basename>` URL sentinel that `with_cached_stylesheet` routes through
  //    `libxslt::parser:: parse_bytes`; subsequent `xsl:import` references inside that stylesheet
  //    compose against this base URI and re-enter our callback, so the whole chain stays in memory.
  let filename = Path::new(stylesheet)
    .file_name()
    .and_then(|f| f.to_str())
    .unwrap_or(stylesheet);
  if embedded_xslt::lookup(filename).is_some() {
    embedded_xslt::install_callback_once();
    return Ok(format!("{}{}", embedded_xslt::URL_PREFIX, filename));
  }
  Err(PostError::Processing(format!(
    "No stylesheet '{}' found!",
    stylesheet
  )))
}

/// The bundled resource `src` names by its bare name: a path (`theme/LaTeXML.css`) names its writer's own file.
fn bundled_by_name(src: &str) -> Option<&'static [u8]> {
  let bare = Path::new(src).file_name().is_some_and(|name| name == src);
  embedded_resources::bundled(src, src).filter(|_| bare)
}

/// Disk-only lookup for a CSS/JS/icon resource, in Perl's order (Pathname.pm:321-341 `candidate_pathnames`): each of
/// `search_paths`, the source's folder first, then the working directory, for the name as given and then under
/// `info.subdir`. Embedded (compile-time-bundled) assets are the caller's fallback, so a file on disk wins, but an
/// empty file under a bundled resource's bare name is none (OXIDIZED_DESIGN_DIVERGENCES #1583), nor is one that holds
/// this binary's copy or an earlier release's (#1165): only a user's own file is found.
///
/// Returns the file and the directory it was found under (the working directory or the search path), which its
/// `@import`s are read from; a file named outside both is its own directory's. A file found under one that resolves
/// outside it, through a symbolic link, is skipped with a Warning (OXIDIZED_DESIGN_DIVERGENCES #1166).
fn find_resource_file(
  src: &str,
  info: Option<&ResourceInfo>,
  search_paths: &[&str],
) -> Option<(String, String)> {
  let name = Path::new(src).file_name()?.to_str()?;
  let mut candidates = vec![src.to_string()];
  if let Some(info) = info {
    candidates.push(format!("{}/{}", info.subdir, name));
    candidates.push(format!("{}/{}", info.subdir, src));
    candidates.dedup();
  }
  // The folder of a source named without one is "", the working directory.
  let mut places: Vec<&str> = Vec::new();
  for place in search_paths.iter().copied().chain(["."]) {
    let place = if place.is_empty() { "." } else { place };
    if !places.contains(&place) {
      places.push(place);
    }
  }
  let found_under = |path: &str, base: &str| {
    if pathname::is_contained(path, base).is_none() {
      let own = Path::new(path)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
      return Some((path.to_string(), own.to_string_lossy().into_owned()));
    }
    if resolves_inside(Path::new(path), base) {
      return Some((path.to_string(), base.to_string()));
    }
    Warn!(
      "unexpected",
      src,
      "{} resolves outside {}; not used",
      path,
      base
    );
    None
  };
  // A confined conversion never looks outside its roots (OXIDIZED_DESIGN_DIVERGENCES #1183): a name that points out
  // of them (absolute, or with a `..` part), or through a link in a root that leads out, and is found nowhere inside
  // is refused when it names a file, else missing.
  let ours = bundled_by_name(src);
  let bundled = ours.is_some();
  let points_out = pathname::is_absolute(src) || src.split(['/', '\\']).any(|part| part == "..");
  let readable = |path: &str| {
    if pathname::read_allowed(path) {
      return fs::metadata(path).is_ok_and(|m| m.is_file() && !(bundled && m.len() == 0));
    }
    if (points_out || pathname::refused_inside(path)) && pathname::refused_exists(path) {
      pathname::refuse(src);
    }
    false
  };
  pathname::requested_as(src, || {
    for candidate in &candidates {
      let places = if pathname::is_absolute(candidate) {
        &["."]
      } else {
        &places[..]
      };
      for place in places {
        // (not `pathname::concat`, which folds a `..` that the system reads through a link)
        let path = match *place {
          "." => candidate.clone(),
          place => format!("{place}/{candidate}"),
        };
        // (the working directory serves an operator's `../x.css` also where the source lies in it)
        if *place != "." && pathname::leaves_source(&path, place) {
          continue;
        }
        if readable(&path)
          && let Some(found) = found_under(&path, place)
          && !ours.is_some_and(|bytes| is_ours(Path::new(&found.0), bytes))
        {
          return Some(found);
        }
      }
    }
    None
  })
}

/// Whether the file a read of `path` opens lies in `root`: an existing one as the system opens it
/// ([`pathname::opens_inside`]), a missing one through its existing parent. A file that is no link itself lies in its
/// folder, so only that is resolved: a file another process replaces at the moment may have no name of its own.
fn resolves_inside(path: &Path, root: &str) -> bool {
  let is_link = fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink());
  let named = match (path.file_name(), path.parent()) {
    (Some(_), Some(folder)) if folder.as_os_str().is_empty() && !is_link => Path::new("."),
    (Some(_), Some(folder)) if !is_link => folder,
    _ => path,
  };
  pathname::opens_inside(named, root).unwrap_or_else(|| {
    pathname::is_contained(
      &pathname::resolved(&path.to_string_lossy()),
      &pathname::resolved(root),
    )
    .is_some()
  })
}

/// OD #1166: a stylesheet's `@import` copies stay in the destination and are read from inside the directory the
/// stylesheet was found under, a symbolic link followed on either side.
#[cfg(test)]
mod css_copy_containment_tests {
  use std::{collections::HashSet, fs, path::Path};

  use latexml_core::common::error::{LogStatus, get_status};

  use super::{RESOURCE_CSS, Roots, copy_css_imports, find_resource_file, resolves_inside};

  /// `src/top.css` holding `css` is copied to `out/top.css`; `victim/` and `secret.txt` lie outside both.
  struct Row {
    name:     &'static str,
    css:      &'static str,
    files:    &'static [(&'static str, &'static str)],
    /// (link, target), both under the work directory.
    links:    &'static [(&'static str, &'static str)],
    copied:   &'static [(&'static str, &'static str)],
    warnings: usize,
  }

  const NESTED: &[(&str, &str)] = &[
    ("src/parts/a.css", "@import url(\"../b.css\");\n"),
    ("src/parts/deep/c.css", "@import url( \"../../b2.css\" );\n"),
    ("src/b.css", "/*b*/\n"),
    ("src/b2.css", "/*b2*/\n"),
  ];

  fn rows() -> Vec<Row> {
    let mut rows = vec![Row {
      name:     "nested in-root ../ imports",
      css:      "@import url(\"parts/a.css\"); @import \"parts/deep/c.css\"; body{}\n",
      files:    NESTED,
      links:    &[],
      copied:   &[
        ("out/parts/a.css", "@import url(\"../b.css\");\n"),
        ("out/parts/deep/c.css", "@import url( \"../../b2.css\" );\n"),
        ("out/b.css", "/*b*/\n"),
        ("out/b2.css", "/*b2*/\n"),
      ],
      warnings: 0,
    }];
    if cfg!(unix) {
      rows.extend([
        Row {
          name:     "a link in the destination",
          css:      "@import url(\"L/evil.css\");\n",
          files:    &[("src/L/evil.css", "FROM-SRC\n")],
          links:    &[("out/L", "victim")],
          copied:   &[],
          warnings: 1,
        },
        // The URL names out/evil.css.
        Row {
          name:     "a link then .. in the destination",
          css:      "@import url(\"L/../evil.css\");\n",
          files:    &[("src/evil.css", "FROM-SRC\n"), ("src/L/keep", "")],
          links:    &[("out/L", "victim/sub")],
          copied:   &[("out/evil.css", "FROM-SRC\n")],
          warnings: 0,
        },
        Row {
          name:     "an import that links to a host file",
          css:      "@import url(\"s.css\");\n",
          files:    &[],
          links:    &[("src/s.css", "secret.txt")],
          copied:   &[],
          warnings: 1,
        },
        Row {
          name:     "an import through a folder link out of the source",
          css:      "@import url(\"L/secret.txt\");\n",
          files:    &[],
          links:    &[("src/L", "")],
          copied:   &[],
          warnings: 1,
        },
        // The URL names src/secret.txt, which is missing.
        Row {
          name:     "a link inside the source then ..",
          css:      "@import url(\"a/b/c/L/../../../../secret.txt\");\n",
          files:    &[("src/a/b/c/keep", ""), ("src/x/y/z/keep", "")],
          links:    &[("src/a/b/c/L", "src/x/y/z")],
          copied:   &[],
          warnings: 1,
        },
        Row {
          name:     "a link that stays in the source",
          css:      "@import \"alias.css\";\n",
          files:    &[("src/b.css", "/*b*/\n")],
          links:    &[("src/alias.css", "src/b.css")],
          copied:   &[("out/alias.css", "/*b*/\n")],
          warnings: 0,
        },
      ]);
    }
    rows
  }

  fn write(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
  }

  #[cfg(unix)]
  fn link(at: &Path, target: &Path) {
    fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(target, at).unwrap();
  }
  #[cfg(not(unix))]
  fn link(_: &Path, _: &Path) {}

  #[test]
  fn css_imports_stay_inside_their_roots() {
    for row in rows() {
      let work = tempfile::tempdir().unwrap();
      let w = work.path();
      write(&w.join("victim/evil.css"), "ORIGINAL\n");
      fs::create_dir_all(w.join("victim/sub")).unwrap();
      write(&w.join("secret.txt"), "SECRET\n");
      write(&w.join("src/top.css"), row.css);
      write(&w.join("out/top.css"), row.css);
      for (path, body) in row.files {
        write(&w.join(path), body);
      }
      for (at, target) in row.links {
        link(&w.join(at), &w.join(target));
      }
      let (src, out) = (w.join("src"), w.join("out"));
      let roots = Roots {
        dest:         &out.to_string_lossy(),
        source:       &src.to_string_lossy(),
        search_paths: &[],
        kept:         &Default::default(),
      };
      let before = get_status(LogStatus::Warning);
      copy_css_imports(
        &src.join("top.css"),
        &out.join("top.css"),
        &roots,
        &mut HashSet::new(),
      );
      let name = row.name;
      assert_eq!(
        get_status(LogStatus::Warning) - before,
        row.warnings,
        "{name}"
      );
      assert_eq!(
        fs::read_to_string(w.join("victim/evil.css")).unwrap(),
        "ORIGINAL\n",
        "{name}"
      );
      for (path, body) in row.copied {
        assert_eq!(
          fs::read_to_string(w.join(path)).ok().as_deref(),
          Some(*body),
          "{name}: {path}"
        );
      }
      let mut written: Vec<String> = Vec::new();
      let mut stack = vec![out.clone(), w.join("victim")];
      while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
          let path = entry.path();
          if entry.file_type().unwrap().is_dir() {
            stack.push(path);
          } else if entry.file_type().unwrap().is_file() {
            assert_ne!(
              fs::read_to_string(&path).unwrap(),
              "SECRET\n",
              "{name}: {}",
              path.display()
            );
            written.push(
              path
                .strip_prefix(w)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/"),
            );
          }
        }
      }
      written.sort();
      let mut expected: Vec<String> = row
        .copied
        .iter()
        .map(|(path, _)| path.to_string())
        .collect();
      expected.extend(["out/top.css".to_string(), "victim/evil.css".to_string()]);
      expected.sort();
      assert_eq!(written, expected, "{name}");
    }
  }

  /// A file is inside its folder without being resolved itself; a link is judged by where it leads.
  #[test]
  fn a_file_is_judged_by_its_folder_and_a_link_by_its_target() {
    let work = tempfile::tempdir().unwrap();
    let w = work.path();
    write(&w.join("src/sub/a.css"), "");
    write(&w.join("secret.txt"), "");
    let (inside, outside) = (true, false);
    let mut rows = vec![
      ("src/sub/a.css", inside),
      ("src/sub/missing.css", inside),
      ("src/none/missing.css", inside),
      ("src/sub/..", inside),
      ("src/..", outside),
      ("secret.txt", outside),
      ("src/../secret.txt", outside),
    ];
    if cfg!(unix) {
      for (at, target) in [
        ("src/in.css", "src/sub/a.css"),
        ("src/out.css", "secret.txt"),
        ("src/up", ""),
        ("else/back.css", "src/sub/a.css"),
        ("to_src", "src"),
      ] {
        link(&w.join(at), &w.join(target));
      }
      rows.extend([
        ("src/in.css", inside),
        ("src/out.css", outside),
        ("src/up/secret.txt", outside),
        ("src/up/src/sub/a.css", inside),
        ("else/back.css", inside),
        ("to_src/sub/a.css", inside),
      ]);
    }
    let root = w.join("src").to_string_lossy().into_owned();
    for (path, expected) in rows {
      assert_eq!(resolves_inside(&w.join(path), &root), expected, "{path}");
    }
  }

  /// The stylesheet itself: found under a search path only when it resolves inside it.
  #[test]
  fn a_found_stylesheet_resolves_inside_its_search_path() {
    let work = tempfile::tempdir().unwrap();
    let sp = work.path().join("paper");
    write(
      &sp.join("resources/CSS/containment-row-plain.css"),
      "/*plain*/\n",
    );
    let sp_str = sp.to_string_lossy().into_owned();
    let before = get_status(LogStatus::Warning);
    let found = find_resource_file("containment-row-plain.css", Some(&RESOURCE_CSS), &[&sp_str]);
    assert_eq!(
      found,
      Some((
        format!("{sp_str}/resources/CSS/containment-row-plain.css"),
        sp_str.clone()
      ))
    );
    assert_eq!(get_status(LogStatus::Warning), before);
    if cfg!(unix) {
      write(&work.path().join("secret.txt"), "SECRET\n");
      link(
        &sp.join("resources/CSS/containment-row-link.css"),
        &work.path().join("secret.txt"),
      );
      let found = find_resource_file("containment-row-link.css", Some(&RESOURCE_CSS), &[&sp_str]);
      assert_eq!(found, None);
      assert_eq!(get_status(LogStatus::Warning) - before, 1);
      // A link then `..` (Gemini A.2): `a/b/L/../../..` is `paper` as written, the work directory as opened.
      fs::create_dir_all(sp.join("a/b")).unwrap();
      fs::create_dir_all(sp.join("deep/er")).unwrap();
      link(&sp.join("a/b/L"), &sp.join("deep/er"));
      write(&work.path().join("containment-row-climb.css"), "SECRET\n");
      let found = find_resource_file("a/b/L/../../../containment-row-climb.css", None, &[&sp_str]);
      assert_eq!(found, None);
      assert_eq!(get_status(LogStatus::Warning) - before, 2);
    }
  }
}

#[cfg(test)]
mod witnessed_css_delta {
  //! Guards the intentional non-vanilla rules in the bundled default
  //! `LaTeXML.css`: a tcolorbox/minipage foreignobject top-alignment rule
  //! (arXiv **2605.02240**) and the display-equation vertical margin
  //! (issue **#473**), the dark-mode colours of the pop-up note boxes
  //! (issue **#1207**) and of the note marks, and the note popovers (OD #1327). The rest of the
  //! stylesheet is a straight adoption
  //! of upstream vanilla (#312), which we do NOT assert here — the Perl
  //! `LaTeXML/` reference tree is not shipped in the crate, so there is no
  //! ground truth to diff against, and re-sync fidelity is a human/`cp`
  //! responsibility. These tests exist only so that a future "re-vanilla"
  //! sweep can't silently drop a witnessed local delta.
  use super::embedded_resources;

  /// OD #1165: the digest list holds every release's copies, this binary's too where a tag shipped the same bytes;
  /// each embedded stylesheet and script is still `Current` against itself, never an earlier release's.
  #[test]
  fn every_bundled_resource_is_its_own_current_copy() {
    use crate::writer::{Held, held};
    let dir = tempfile::tempdir().expect("tempdir");
    let all = embedded_resources::CSS_FILES
      .iter()
      .chain(embedded_resources::JS_FILES)
      .copied()
      .chain(embedded_resources::AR5IV_CSS.map(|css| (embedded_resources::AR5IV_CSS_NAME, css)));
    let mut seen = 0;
    for (name, content) in all {
      let dest = dir.path().join(name);
      std::fs::write(&dest, content).unwrap();
      assert_eq!(held(&dest, content.as_bytes()), Held::Current, "{name}");
      seen += 1;
    }
    assert!(seen >= 18, "{seen} bundled resources");
  }

  fn bundled_latexml_css() -> &'static str {
    std::str::from_utf8(embedded_resources::lookup("LaTeXML.css").expect("LaTeXML.css is bundled"))
      .expect("LaTeXML.css is valid UTF-8")
  }

  #[test]
  fn witnessed_minipage_delta_stays_present() {
    let css = bundled_latexml_css();
    assert!(
      css.contains("2605.02240")
        && css.contains(
          ".ltx_foreignobject_container:has( > .ltx_foreignobject_content > .ltx_minipage)"
        ),
      "the witnessed minipage top-alignment delta (2605.02240) is missing from LaTeXML.css",
    );
  }

  /// The `@media (prefers-color-scheme: dark)` block of the bundled stylesheet.
  fn dark_block(css: &str) -> &str {
    let start = css
      .find("@media (prefers-color-scheme: dark) {")
      .expect("LaTeXML.css has a dark-mode block");
    let mut depth = 0usize;
    let mut end = css.len();
    for (offset, ch) in css[start..].char_indices() {
      match ch {
        '{' => depth += 1,
        '}' => {
          depth -= 1;
          if depth == 0 {
            end = start + offset;
            break;
          }
        },
        _ => {},
      }
    }
    &css[start..end]
  }

  /// WCAG 2.2 contrast ratio of an `#rrggbb` colour against black or white.
  fn wcag_contrast(hex: &str, on_black: bool) -> f64 {
    let channel = |i: usize| {
      let c = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("an #rrggbb colour")) / 255.0;
      if c <= 0.04045 {
        c / 12.92
      } else {
        ((c + 0.055) / 1.055).powf(2.4)
      }
    };
    let luminance = 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
    if on_black {
      (luminance + 0.05) / 0.05
    } else {
      1.05 / (luminance + 0.05)
    }
  }

  #[test]
  fn dark_mode_note_mark_meets_text_contrast() {
    // OD #1327: the light page keeps Perl's blue mark (8.6:1 on white); on the black dark-mode page and note box
    // blue gives 2.4:1, below WCAG 1.4.3's 4.5:1, so the dark block recolours the mark.
    let css = bundled_latexml_css();
    assert!(
      css.contains(".ltx_note_mark    { color:blue; }"),
      "the light-mode note mark is no longer Perl's blue"
    );
    let dark = dark_block(css);
    let rule = &dark[dark
      .find("  .ltx_note_mark {\n")
      .expect("the dark block recolours .ltx_note_mark")..];
    let colour = rule[..rule.find('}').expect("the rule closes")]
      .split("color: ")
      .nth(1)
      .and_then(|v| v.get(..7))
      .expect("the rule sets an #rrggbb color");
    let ratio = wcag_contrast(colour, true);
    assert!(
      ratio >= 4.5,
      "the dark-mode note mark {colour} has {ratio:.2}:1 on black, below WCAG 1.4.3's 4.5:1"
    );
  }

  #[test]
  fn note_popover_delta_stays_present() {
    // OD #1327: a note's mark holds a button that opens its content as a native popover. Each rule is asserted whole:
    // without the reset the UA's `[popover]` box moves the hover pop-up; without the open rule the note is the UA's
    // small centred box; without the button rule the mark looks like a form button.
    let css = bundled_latexml_css();
    let rule = |selector: &str| -> &str {
      let start = css
        .find(selector)
        .unwrap_or_else(|| panic!("LaTeXML.css lacks `{selector}` (OD #1327)"));
      &css[start..=start + css[start..].find('}').expect("the rule closes")]
    };
    let squash = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
      squash(rule(":where(.ltx_note_content[popover]) {")),
      ":where(.ltx_note_content[popover]) { position:static; inset:auto; margin:0; width:auto; height:auto; overflow:visible; \
       color:inherit; }"
    );
    assert_eq!(
      squash(rule(".ltx_note:hover .ltx_note_content,")),
      ".ltx_note:hover .ltx_note_content, .ltx_note .ltx_note_content:hover { display:block; position:absolute; \
       z-index:10; }",
      "the hover pop-up rule must not also match an open popover's focus (`:focus-within` would make it absolute)"
    );
    assert_eq!(
      squash(rule(".ltx_note_mark > button {")),
      ".ltx_note_mark > button { font:inherit; color:inherit; background:none; border:0; margin:0; padding:0; \
       cursor:pointer; }"
    );
    assert_eq!(
      squash(rule(".ltx_note_mark > button:focus-visible,")),
      ".ltx_note_mark > button:focus-visible, .ltx_note .ltx_note_content:popover-open:focus-visible { outline:2px \
       auto; outline-offset:1px; }"
    );
    assert_eq!(
      squash(rule(".ltx_note .ltx_note_content:popover-open {")),
      ".ltx_note .ltx_note_content:popover-open { display:block; position:fixed; inset:0; margin:auto; \
       width:fit-content; height:fit-content; box-sizing:border-box; max-width:min(40em, 90vw); max-height:80vh; \
       overflow:auto; }"
    );
    // PR 1354 (Edge + Narrator): Esc gives the focus back to the mark; a pointer still over it must not show the hover
    // preview, which the screen reader read again. Child combinators: a note in a note's content keeps its inline text.
    assert_eq!(
      squash(rule("@media screen {\n  .ltx_note:has(")),
      "@media screen { .ltx_note:has(> .ltx_note_mark > button:focus-visible) > .ltx_note_outer > \
       .ltx_note_content[popover]:not(:popover-open) { display:none; }"
    );
    // PR 1354 (Edge print to PDF): a closed popover is display:none, so without these rules no footnote prints. The
    // text follows its mark in brackets, as ar5iv-css's print.css; its mark copy, tag and "footnotetext:" stay out.
    let print = &css[css
      .find("@media print {")
      .expect("LaTeXML.css prints its footnotes (OD #1327)")..];
    let print = &print[..=print.find("\n}").expect("the print block closes") + 1];
    let sel = ":is(.ltx_role_footnote, .ltx_role_footnotetext) > .ltx_note_outer > .ltx_note_content[popover]";
    assert_eq!(
      squash(print),
      squash(&format!(
        "@media print {{ :is(.ltx_role_footnote, .ltx_role_footnotetext):has(> .ltx_note_outer > \
         .ltx_note_content[popover]) {{ display:inline; }} {sel} {{ display:inline; position:static; max-width:none; \
         max-height:none; overflow:visible; font-size:inherit; margin:0; padding:0; border:0; background:none; \
         box-shadow:none; }} {sel} > .ltx_note_mark, {sel} .ltx_tag_note, {sel} > .ltx_note_type {{ display:none; }} \
         {sel}::before {{ content:\" [\"; }} {sel}::after {{ content:\"]\"; }} }}"
      ))
    );
    // A note in a note (A&A `\tablefoottext`) is no popover: wherever its parent shows (hover pop-up, open popover),
    // its text runs inline, without the content's copy of its mark or a "footnotetext:" label. The hover rule matches
    // the inner content too, at equal specificity, so these rules must follow it.
    assert_eq!(
      squash(rule(".ltx_note_content .ltx_note {")),
      ".ltx_note_content .ltx_note { display:inline; }"
    );
    assert!(
      css.find(".ltx_note_content .ltx_note .ltx_note_outer,")
        > css.find(".ltx_note:hover .ltx_note_content,"),
      "the nested-note rules must come after the hover pop-up rule, which would set the inner content absolute"
    );
    assert_eq!(
      squash(rule(".ltx_note_content .ltx_note > .ltx_note_mark {")),
      ".ltx_note_content .ltx_note > .ltx_note_mark { position:static; }",
      "a mark in a note's content is absolute (Perl's rule for the content's own mark), so the inner marks would pile up"
    );
    assert_eq!(
      squash(rule(".ltx_note_content .ltx_note .ltx_note_outer,")),
      ".ltx_note_content .ltx_note .ltx_note_outer, .ltx_note_content .ltx_note \
       .ltx_note_content { display:inline; position:static; max-width:none; font-size:inherit; margin:0; padding:0 0 \
       0 0.2em; border:0; box-shadow:none; background:none; }"
    );
    assert_eq!(
      squash(rule(
        ".ltx_note_content .ltx_note .ltx_note_content > .ltx_note_mark,"
      )),
      ".ltx_note_content .ltx_note .ltx_note_content > .ltx_note_mark, .ltx_note_content \
       .ltx_note.ltx_role_footnotetext .ltx_note_type { display:none; }"
    );
  }

  #[test]
  fn dark_mode_note_popup_delta_stays_present() {
    let dark = dark_block(bundled_latexml_css());
    assert!(
      dark.contains("#1207")
        && dark.contains("  .ltx_note_content,\n")
        && dark.contains(".ltx_author_notes:hover .ltx_author_notes_content,")
        && dark.contains(".ltx_pubnotes:hover .ltx_pubnotes_content,")
        && dark.contains("background-color: black;"),
      "the dark-mode pop-up note delta (issue #1207) is missing from LaTeXML.css's dark block: a note's \
       pop-up would keep its white box under the page's white text and read blank",
    );
  }

  #[test]
  fn equation_display_margin_delta_stays_present() {
    let css = bundled_latexml_css();
    assert!(
      css.contains("#473")
        && css.contains(".ltx_eqn_table, .ltx_eqn_div { margin-top:1em; margin-bottom:1em; }"),
      "the display-equation vertical-margin delta (issue #473) is missing from LaTeXML.css: \
       adjacent display equations would render touching, unlike TeX's \\abovedisplayskip",
    );
  }

  #[test]
  fn verbatim_whitespace_delta_stays_present() {
    let css = bundled_latexml_css();
    assert!(
      css.contains("#431")
        && css.contains(".ltx_verbatim { white-space:pre; }")
        && css.contains(".ltx_text.ltx_verbatim.ltx_inline-block"),
      "the verbatim whitespace/line-block delta (issue #431) is missing from LaTeXML.css: \
       plain verbatim would collapse to one line under vanilla's nowrap, and fancyvrb \
       source lines would reflow side-by-side with their indentation collapsed",
    );
    // Issues #431/#702 at a phone width: inline \verb wraps (not in a nowrap table
    // cell), a breaklines line's \parbox drops the markup's newlines while its text
    // keeps its spaces, and shrinks in a flex row (through an id-carrying ltx_text
    // wrapper too); lines and xleftmargin's wrapper are capped (Chrome at 375 px:
    // page 488 -> 375, frame scrollWidth 468 -> 330); the wrapper is a flex row, so
    // its U+2003 margin indents the line rather than take a row (issue 853: row
    // 30 -> 15 px). The browser half is `browser_render_verbatim_narrow`.
    for rule in [
      "code.ltx_verbatim { white-space:pre-wrap; overflow-wrap:break-word; }",
      ".ltx_td code.ltx_verbatim, .ltx_th code.ltx_verbatim { white-space:pre; }",
      ".ltx_verbatim .ltx_parbox { white-space:normal; }",
      ".ltx_verbatim .ltx_parbox .ltx_p { white-space:pre-wrap; }",
      ".ltx_text.ltx_verbatim.ltx_inline-block { display:block; text-indent:0; min-height:1lh; \
       max-width:100%; }",
      ".ltx_text.ltx_inline-block:has(> .ltx_text.ltx_verbatim.ltx_inline-block) { display:flex; \
       text-indent:0; max-width:100%; }",
      ".ltx_text.ltx_inline-block > .ltx_text.ltx_verbatim.ltx_inline-block { min-width:0; }",
      ".ltx_text.ltx_verbatim.ltx_inline-block:has(> .ltx_parbox, > .ltx_text > .ltx_parbox) { \
       display:flex; }",
      ".ltx_verbatim > .ltx_text:has(> .ltx_parbox) { display:contents; }",
      ".ltx_verbatim > .ltx_parbox, .ltx_verbatim > .ltx_text > .ltx_parbox { flex-shrink:1; \
       min-width:0; }",
      ".ltx_framed.ltx_framed_verbatim { display:block; width:fit-content; }",
    ] {
      assert!(
        css.contains(rule),
        "LaTeXML.css lost the verbatim rule `{rule}` (issues #431/#702/853)"
      );
    }
  }

  #[test]
  fn dashed_border_delta_follows_the_border_rules() {
    // arydshln's dashed rules (`ltx_border_<side>_dashed`, OD #1025) set only the style, after every border shorthand
    // (`.ltx_border_tt` and the light `.ltx_border_T` reset it), so the width and a `cssstyle` rule colour stay.
    let css = bundled_latexml_css();
    let last_shorthand = css
      .find(".ltx_border_L  {")
      .expect("the light left border rule");
    for rule in [
      ".ltx_border_t_dashed { border-top-style:dashed; }",
      ".ltx_border_r_dashed { border-right-style:dashed; }",
      ".ltx_border_b_dashed { border-bottom-style:dashed; }",
      ".ltx_border_l_dashed { border-left-style:dashed; }",
    ] {
      let at = css
        .find(rule)
        .unwrap_or_else(|| panic!("LaTeXML.css lost the dashed border rule `{rule}`"));
      assert!(
        at > last_shorthand,
        "`{rule}` must follow the border shorthands"
      );
    }
  }

  #[test]
  fn author_line_delta_stays_present() {
    // Issue #783 (OXIDIZED_DESIGN_DIVERGENCES #1051): an author whose contacts are all lines of the author block
    // (`ltx_author_line`) or notes shows the lines under the name, not behind the starred pop-up; a note keeps the star
    // (1112.2930), its notes shown in the card's flow on hover (math0111266); the browser half is
    // `cluster_cli::browser_render_author_lines`.
    const CARD: &str =
      ":not(:has(.ltx_contact:not(.ltx_author_line):not(.ltx_role_note):not(.ltx_role_thanks)))";
    let css = bundled_latexml_css();
    for rule in [
      format!("DOC .ltx_creator:has(.ltx_author_line){CARD} {{\n    display:inline-block;"),
      format!("DOC .ltx_author_notes{CARD}:has(.ltx_author_line) {{\n    display:inline; }}"),
      format!(
        "DOC .ltx_author_notes{CARD}:has(.ltx_author_line):not(:has(.ltx_role_note, \
         .ltx_role_thanks)):before {{\n    content:none; }}"
      ),
      format!(
        "DOC .ltx_author_notes{CARD}:has(.ltx_author_line) .ltx_contact:not(.ltx_author_line) {{\n    display:none; }}"
      ),
      // on hover a note joins the card's flow: two notes, or a note and the lines, never overlap (math0111266)
      format!(
        "DOC .ltx_author_notes{CARD}:has(.ltx_author_line):hover .ltx_contact:not(.ltx_author_line) {{\n    \
         display:block; position:static; contain:inline-size;"
      ),
      format!(
        "DOC .ltx_author_notes{CARD}:has(.ltx_author_line) .ltx_author_line .ltx_contact_name {{ display:none; }}"
      ),
    ] {
      let rule = rule.replace("DOC", ".ltx_document:not(.ltx_authors_multiline)");
      assert!(
        css.contains("#783") && css.contains(&rule),
        "LaTeXML.css lost the author-line rule `{rule}` (issue #783)"
      );
    }
    // a mixed author's pop-up keeps its "Affiliation:" labels: the label hide is scoped to the card
    assert!(
      !css.contains("\n.ltx_author_line .ltx_contact_name"),
      "an unscoped author-line label hide"
    );
  }

  #[test]
  fn shared_author_note_delta_stays_present() {
    // OXIDIZED_DESIGN_DIVERGENCES #1052 (DG's rulings of 2026-11-16): a marked author note follows the name, set as
    // text; where an author's lines show under the name (the #783 card, ltx_authors_multiline) its marked notes show
    // there, each headed by its mark, one author's too (DG 2026-11-17, 2506.06941's †; 2606.00446, 2407.07614,
    // 1706.03762). An
    // unmarked note is no one author's (IEEEtran's \thanks, 1510.02728): no rule shows it under the name. A pure name's
    // mark-only note (ltx_role_footnotemark, 0801.1438) shows its mark there too; a body under the name floats, so the
    // marks after it stay on the name's line; consecutive marks are parted by a comma. The browser half is
    // `cluster_cli::browser_render_author_lines`. A shared note's other marks carry a hidden copy of it
    // (`ltx_note_copy`, DG 2026-11-17), which the card never floats under the name: its classic pop-up alone shows it.
    const CARD: &str = ".ltx_document:not(.ltx_authors_multiline) .ltx_creator:has(.ltx_author_line):not(:has(\
                        .ltx_contact:not(.ltx_author_line):not(.ltx_role_note):not(.ltx_role_thanks)))";
    let card = format!(":is({CARD}, .ltx_authors_multiline .ltx_creator)");
    let lines = format!("{card} .ltx_annotated_personname > .ltx_note");
    let body = ".ltx_note_outer:not(.ltx_note_copy)";
    let css = bundled_latexml_css();
    for rule in [
      ".ltx_annotated_personname:has(> .ltx_note) { display:inline; }".to_string(),
      ".ltx_note_shared > .ltx_note_mark > a { color:inherit; text-decoration:none; }".to_string(),
      format!("{lines} {{ display:inline; }}"),
      format!("{lines} > {body} .ltx_note_content {{\n    display:block; position:static; float:inline-start; clear:both; width:100%;"),
      format!("{lines} > {body} .ltx_note_content .ltx_note_mark {{ position:static; }}"),
      format!("{lines} > {body} .ltx_note_type {{ display:none; }}"),
      ".ltx_annotated_personname > .ltx_note:has(~ .ltx_note) > .ltx_note_mark::after { content:\",\"; }".to_string(),
    ] {
      assert!(
        css.contains("#1052") && css.contains(&rule),
        "LaTeXML.css lost the shared author note rule `{rule}` (#1052)"
      );
    }
    assert!(
      !css.contains(&format!(
        "{lines}:not(.ltx_note_shared):not(.ltx_role_footnotemark) .ltx_note_mark"
      )),
      "LaTeXML.css hides a one-author note's mark again (DG 2026-11-17: every marked note shows the mark the PDF prints)"
    );
    assert!(
      !css.contains(&format!("{card} > .ltx_note")),
      "LaTeXML.css shows an unmarked author note under the name (#1052, 1510.02728)"
    );
  }

  #[test]
  fn constrained_equation_overflow_delta_stays_present() {
    // Issue #533: display math in a p{} cell, \parbox, minipage or table cell is a block within its box (it escaped
    // and scattered across the page). Issue #972: that block is no scroll box (Chrome drew a phantom vertical
    // scrollbar on every in-cell display, and a lowered \raisebox was clipped); the box grows to its display, and a
    // note scrolls a too-wide one. The browser half is `cluster_cli::browser_render_eqn_rows_in_cells`.
    let css = bundled_latexml_css();
    for rule in [
      ".ltx_inline-block .ltx_eqn_table,\n.ltx_td .ltx_eqn_table { display:block; max-width:100%; }",
      ":is(.ltx_inline-block, .ltx_inline-logical-block, .ltx_minipage, .ltx_parbox):has(.ltx_eqn_table) {\n  \
       min-width:min-content; }",
      ":is(.ltx_inline-block, .ltx_inline-logical-block, .ltx_minipage, .ltx_parbox, .ltx_td) :is(.ltx_eqn_center_padleft, .ltx_eqn_center_padright) {\n  \
       min-width:0; }",
      ".ltx_note_content:has(.ltx_eqn_table) { overflow-x:auto; }",
    ] {
      assert!(
        css.contains("#533") && css.contains("#972") && css.contains(rule),
        "LaTeXML.css lost the constrained-equation rule `{rule}` (issues #533, #972)"
      );
    }
    assert!(
      !css.contains("display:block; overflow-x:auto; max-width:100%;"),
      "a display in a box is a scroll container again (issue #972: phantom vertical scrollbars)"
    );
  }

  #[test]
  fn equation_tag_and_mathjax_deltas_stay_present() {
    // Issues #810 (a one-row equation centred in the full line, its tag beside it: Chrome/Firefox at
    // 375 px, the long `\tag` over its formula -> beside it; multi-row tables keep a tag column) and
    // #475 (MathJax 2.1 offline: consecutive displays 53 -> 21 px apart, native 18, in a table or a
    // minipage); the browser half is `cluster_cli::browser_render_eqn_tags`.
    let css = bundled_latexml_css();
    for (issue, rule) in [
      ("#810", ".ltx_eqn_eqno { max-width:none; }"),
      (
        "#810",
        ".ltx_equation.ltx_eqn_table > * > .ltx_eqn_row:only-child:has(> .ltx_eqn_center_padleft) {\n  \
         display:grid; grid-template-columns:minmax(2em,1fr) auto 1fr; align-items:center; }",
      ),
      (
        "#475",
        ".ltx_eqn_table .ltx_eqn_cell > mjx-container[display=\"true\"],\n\
         .ltx_eqn_table .ltx_eqn_cell > .MathJax_Display { margin-top:0; margin-bottom:0; }",
      ),
    ] {
      assert!(
        css.contains(issue) && css.contains(rule),
        "LaTeXML.css lost the issue {issue} rule `{rule}`"
      );
    }
  }

  #[test]
  fn equation_rows_in_inline_context_delta_stays_present() {
    // Issue #972: a display in a p{} cell, \parbox or minipage is written as spans; its tbody spans are row groups
    // (Chrome/Firefox: the rows of an `aligned` ran side by side, scrolled out of the cell), the tabular's cell padding
    // stays off its cells, and the align column gap is keyed on classes; its cells keep the UA's 1px <td> padding
    // (Chrome: a gather*'s rows touched) and a row of one colspan cell (\intertext) is a block (it wrapped in the first
    // column), as is the span table itself in a note or minipage, where no `ltx_inline-block`/`ltx_td` boxes it. The
    // spanning cell of a span table is marked by the class `ltx_colspan` (a span takes no colspan attribute). The
    // browser half is `cluster_cli::browser_render_eqn_rows_in_cells`.
    let css = bundled_latexml_css();
    for rule in [
      "span.ltx_eqn_table > span:not([class]) { display:table-row-group; }",
      "span.ltx_eqn_table { display:block; max-width:100%; }",
      ".ltx_tabular .ltx_eqn_cell { padding:0; }",
      ".ltx_eqn_align .ltx_equation > .ltx_align_left + .ltx_align_right,",
      ".ltx_eqn_eqnarray .ltx_eqn_lefteqn + .ltx_eqn_row > .ltx_align_right { min-width:2em; }",
      "span.ltx_eqn_table .ltx_eqn_cell { padding:1px; }",
      "span.ltx_eqn_table > span:not([class]):has(> .ltx_eqn_row > .ltx_eqn_cell:is([colspan], .ltx_colspan):only-child),\n\
       span.ltx_eqn_table > span:not([class]) > .ltx_eqn_row:has(> .ltx_eqn_cell:is([colspan], .ltx_colspan):only-child),\n\
       span.ltx_eqn_table > span:not([class]) > .ltx_eqn_row > .ltx_eqn_cell:is([colspan], .ltx_colspan):only-child { display:block; }",
    ] {
      assert!(
        css.contains("#972") && css.contains(rule),
        "LaTeXML.css lost the issue #972 rule `{rule}`"
      );
    }
  }

  #[test]
  fn item_tag_first_baseline_delta_stays_present() {
    // Issue 1209: an item's paragraph aligns by its first baseline, so its tag shares that line under a site's
    // `.ltx_p{line-height:1.5em}` (Chrome 3 px, Firefox 0.5 px high before); behind @supports, as a browser
    // without baseline-source aligns an inline-block by its last line; a first `.ltx_p` that is empty
    // (`\item \mbox{} \[…\]`) or holds only an empty anchor before a display (`\item \hypertarget{ht}{}
    // \begin{align}`) keeps the top, its label on a line above the display. The browser half is
    // `cluster_cli::browser_render_item_tags`.
    let css = bundled_latexml_css();
    assert!(
      css.contains("issue 1209")
        && css.contains(
          "@supports (baseline-source:first) {\n  \
           .ltx_item .ltx_tag + .ltx_para:has(> .ltx_p:first-child:not(:empty))\
           :not(:has(> .ltx_p:first-child > .ltx_anchor:empty:last-child)\
           :has(> .ltx_p:first-child + :is(.ltx_equation, .ltx_equationgroup))) {\n    \
           vertical-align:baseline; baseline-source:first; } }"
        ),
      "LaTeXML.css lost the issue 1209 rule: an item's tag rides above its text under a site line-height"
    );
  }

  #[test]
  fn framed_verbatim_responsive_delta_stays_present() {
    let css = bundled_latexml_css();
    assert!(
      css.contains("#525")
        && css.contains(
          ".ltx_framed_verbatim { max-width:100%; overflow-x:auto; box-sizing:border-box; }"
        ),
      "the framed-verbatim responsive-containment delta (issue #525) is missing from \
       LaTeXML.css: a fancyvrb frame=single box spans the print \\linewidth and would push \
       its border off-screen and scroll the whole page on a phone",
    );
  }

  #[test]
  fn float_safe_center_delta_stays_present() {
    // Issue #1135 (OXIDIZED_DESIGN_DIVERGENCES #1199): the class stylesheets' column-flex float centres a child with
    // `safe center`, so one wider than the float starts at its left edge instead of spilling out of scroll reach; the
    // plain `center` comes first as the fallback. The browser half is `browser_render_float_overflow`.
    for name in ["ltx-article.css", "ltx-book.css", "ltx-report.css"] {
      let css =
        std::str::from_utf8(embedded_resources::lookup(name).expect("bundled")).expect("UTF-8");
      assert!(
        css.contains(
          ".ltx_table,\n.ltx_figure { display:flex; flex-direction:column; align-items:center; \
           align-items:safe center; }"
        ),
        "{name} lost the float's `align-items:safe center` after its `center` fallback (issue #1135)"
      );
    }
  }

  #[test]
  fn enum_leftmargin_is_not_inherited() {
    // OXIDIZED_DESIGN_DIVERGENCES #105/#1264: enumitem's `leftmargin` is one list's (`--ltx-enum-leftmargin` in its
    // `cssstyle`, or `ltx_leftmargin_flush`); registered non-inheriting, a plain list nested in it keeps its own
    // indent.
    for name in ["ltx-article.css", "ltx-book.css", "ltx-report.css"] {
      let css =
        std::str::from_utf8(embedded_resources::lookup(name).expect("bundled")).expect("UTF-8");
      assert!(
        css.contains("@property --ltx-enum-leftmargin { syntax:'*'; inherits:false; }"),
        "{name} lost the non-inheriting registration of --ltx-enum-leftmargin: a list nested in a \
         leftmargin=<dim> list would take the outer margin again"
      );
    }
  }

  #[test]
  fn title_pubnote_content_stays_collapsed() {
    // arXiv/html_feedback#6888 (+ #6886): a title footnote (`\thanks`/`\titlenote`,
    // role=note/thanks) stays in the `<h1>` as a `.ltx_pubnotes` block. The bundled
    // CSS must render ONLY the dagger MARK and keep the footnote CONTENT hidden by
    // default, so the title text is the sole rendered language — the reporter saw the
    // footnote text rendered inline in the title (an older deployed build). Guard both
    // halves so a re-vanilla / cleanup sweep cannot silently drop the collapse.
    let css = bundled_latexml_css();
    assert!(
      css.contains(".ltx_pubnotes:before {\n    content:\"\\24D8\""),
      "the title-footnote handle rule (.ltx_pubnotes:before, ⓘ since OXIDIZED_DESIGN_DIVERGENCES #1069) is missing \
       from LaTeXML.css (arXiv/html_feedback#6888)",
    );
    assert!(
      css.contains(".ltx_pubnotes .ltx_pubnotes_content")
        && css.contains("visibility:hidden; opacity:0"),
      "the title-footnote CONTENT-hidden rule (.ltx_pubnotes .ltx_pubnotes_content \
       {{ visibility:hidden }}) is missing from LaTeXML.css: the `\\thanks` text would \
       render inline in the title instead of collapsing to its handle \
       (arXiv/html_feedback#6888)",
    );
  }

  #[test]
  fn no_xsl_key_match_has_a_predicated_descendant_step() {
    // libxslt builds every key at the first key() call, evaluating each `match` as an XPath; libxml2 runs `//X` as
    // one descendant pass only when X has no predicate, so `…//ltx:p[not(ancestor::…)]` ran once per root child:
    // O(children × nodes), a 180 s timeout on a document with no section (0707.2621, 0711.3849, 1806.00577; run 397;
    // WISDOM #105). Keep an exclusion in the key's `use`, not in a predicated `//` step.
    for (name, xsl) in [(
      "LaTeXML-meta-xhtml.xsl",
      include_str!("../resources/XSLT/LaTeXML-meta-xhtml.xsl"),
    )] {
      for key in xsl.split("<xsl:key ").skip(1) {
        let matched = key
          .split("match=\"")
          .nth(1)
          .and_then(|m| m.split('"').next())
          .unwrap_or("");
        let flat: String = matched.split_whitespace().collect::<Vec<_>>().join(" ");
        for step in flat.split("//").skip(1) {
          let head: String = step
            .chars()
            .take_while(|c| !matches!(c, '[' | '|' | '/' | ' '))
            .collect();
          assert!(
            !step[head.len()..].starts_with('['),
            "{name}: an xsl:key match has the predicated descendant step `//{head}[…]`: {flat}"
          );
        }
      }
    }
  }

  #[test]
  fn css_draws_no_footnote_mark_glyph() {
    // DG 2026-11-17 (OXIDIZED_DESIGN_DIVERGENCES #1069): the page carries every mark the PDF prints, and a generated
    // mark only where it prints none, unique against them; a glyph the stylesheet draws is neither, so it is never one
    // of the marks' glyphs. The hover handles for an author's hidden contacts and for the title notes draw ⓘ (Perl:
    // `*` and `†`, which read as a second mark beside a printed one: 2606.00446's "Park**", 2605.10496's title †).
    let css = bundled_latexml_css();
    for glyph in [
      "*", "\\2217", "∗", "\\002020", "\\2020", "†", "\\2021", "‡", "\\00A7", "§", "\\00B6", "¶",
      "\\2016", "‖",
    ] {
      for spaced in ["", " "] {
        let rule = format!("content:{spaced}\"{glyph}\"");
        assert!(
          !css.contains(&rule),
          "LaTeXML.css draws the footnote-mark glyph `{rule}`"
        );
      }
    }
    for handle in [
      ".ltx_author_notes:before {\n    content:\"\\24D8\"",
      ".ltx_pubnotes:before {\n    content:\"\\24D8\"",
    ] {
      assert!(
        css.contains(handle),
        "LaTeXML.css lacks the ⓘ hover handle `{handle}`"
      );
    }
  }
}
