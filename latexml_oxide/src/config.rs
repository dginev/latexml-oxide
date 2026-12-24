//! Every option decided in one place: [`prepare`] ports Perl's `Common/Config.pm` `_prepare_options` (L369-578). A front
//! end (command line, CorTeX worker, editor server, [`crate::api`]) states its options as [`UserOptions`]; [`Prepared`] holds
//! what they come to, with the core's [`Config`] and the post-processing's [`PostPlan`].
//!
//! [`prepare`] opens no file and reads no clock, working directory or environment (`pathname::canonical` alone knows the
//! home directory). So the caller keeps what needs them: an archive's or a directory's main file, an absolute source or
//! staging directory, and the process's own options (`--timeout`, `--max-memory`, `--streaming`, `--log`, `--nobibtex`, …).

use std::{path::Path, rc::Rc};

use latexml_core::{
  common::{Config, DataSize, DigestionMode, OutputFormat, RUNAWAY_ABSORB_LIMIT, RUNAWAY_IF_LIMIT},
  util::pathname,
};
use latexml_post::{crossref::UrlStyle, extract::Whatsout};
use serde::{Deserialize, Serialize};

use crate::post::{PostOptions, SitePlan, default_stylesheet};

/// The options as given, under Perl's names (`Config.pm` `getopt_specification`, L43-161). `None` is "not given",
/// where Perl tests `defined`; a `--opt`/`--noopt` pair arrives as its last value on the command line.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserOptions {
  /// The input: the argument, then the main file found in it. `None` where a front end converts no user-named file.
  pub source:                    Option<String>,
  /// `BibTeX` (`--bibtex`), `LaTeX`; `None` or `auto` leaves it to the source's name.
  pub r#type:                    Option<String>,
  pub whatsin:                   Option<String>,
  pub whatsout:                  Option<String>,
  /// `--embed`: a fragment, unless `whatsout` or a `.zip` destination says otherwise (Perl's sets `whatsout`, L72).
  pub embed:                     bool,
  pub preamble:                  Option<String>,
  pub postamble:                 Option<String>,
  pub destination:               Option<String>,
  pub sitedirectory:             Option<String>,
  pub sourcedirectory:           Option<String>,
  pub format:                    Option<String>,
  pub verbosity:                 i32,
  pub strict:                    Option<bool>,
  pub comments:                  Option<bool>,
  pub includestyles:             Option<bool>,
  /// Keep Perl's defaults where OXIDIZED_DESIGN_DIVERGENCES #1080 changes them (no raw `.sty`/`.cls`, no runaway
  /// limits): a format build, whose dumps stay Perl's, and the worker's ar5iv profile, whose preload sets its own.
  pub perl_defaults:             bool,
  pub inputencoding:             Option<String>,
  pub documentid:                Option<String>,
  pub preload:                   Vec<String>,
  pub paths:                     Vec<String>,
  pub mathparse:                 Option<bool>,
  pub numbersections:            Option<bool>,
  pub source_map:                Option<bool>,
  pub post:                      Option<bool>,
  pub pmml:                      Option<bool>,
  pub cmml:                      Option<bool>,
  pub xmath:                     Option<bool>,
  pub mathtex:                   Option<bool>,
  pub unicodemath:               Option<bool>,
  pub invisibletimes:            Option<bool>,
  pub plane1:                    Option<bool>,
  pub hackplane1:                Option<bool>,
  pub stylesheet:                Option<String>,
  pub xsltparameters:            Vec<String>,
  pub css:                       Vec<String>,
  pub javascript:                Vec<String>,
  pub defaultresources:          Option<bool>,
  pub icon:                      Option<String>,
  pub timestamp:                 Option<String>,
  pub schemadocs:                bool,
  pub split:                     Option<bool>,
  pub splitat:                   Option<String>,
  pub splitpath:                 Option<String>,
  pub splitnaming:               Option<String>,
  pub urlstyle:                  Option<String>,
  pub navtoc:                    Option<String>,
  /// `--graphicimages`.
  pub dographics:                Option<bool>,
  pub graphics_svg_threshold_kb: Option<u32>,
  /// `--cache`: keep `LaTeXML-oxide.cache` in the destination.
  pub cache:                     Option<bool>,
  /// `--dbfile`: the database the documents of one site share.
  pub dbfile:                    Option<String>,
  pub prescan:                   bool,
  pub scan:                      Option<bool>,
}

/// What the options come to.
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
  pub r#type:          Option<String>,
  pub whatsin:         String,
  /// The input is an already converted core document, read by post-processing alone.
  pub xml_input:       bool,
  pub preamble:        Option<String>,
  pub postamble:       Option<String>,
  pub destination:     Option<String>,
  pub sitedirectory:   Option<String>,
  pub sourcedirectory: Option<String>,
  pub format:          String,
  pub whatsout:        Whatsout,
  pub verbosity:       i32,
  pub strict:          Option<bool>,
  pub comments:        Option<bool>,
  pub includestyles:   Option<bool>,
  pub if_limit:        Option<i64>,
  pub absorb_limit:    Option<i64>,
  pub inputencoding:   Option<String>,
  pub documentid:      Option<String>,
  pub preload:         Vec<String>,
  pub paths:           Vec<String>,
  pub mathparse:       Option<bool>,
  pub numbersections:  Option<bool>,
  pub source_map:      Option<bool>,
  pub split:           bool,
  /// A `--splitat` naming no sectioning level: the front end's to report.
  pub splitat_warning: Option<String>,
  /// The post-processing; `None`: the core's document is the output (Perl's `post`).
  pub post:            Option<PostPlan>,
}

/// [`PostOptions`], owned: what the front ends hand to post-processing and a render to its worker processes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostPlan {
  pub pmml:                      bool,
  pub cmml:                      bool,
  pub keep_xmath:                bool,
  pub stylesheet:                Option<String>,
  pub destination:               Option<String>,
  pub source_directory:          Option<String>,
  pub site_directory:            Option<String>,
  pub search_paths:              Vec<String>,
  pub default_resources:         bool,
  pub css_files:                 Vec<String>,
  pub js_files:                  Vec<String>,
  pub noinvisibletimes:          bool,
  pub plane1:                    bool,
  pub hackplane1:                bool,
  pub mathtex:                   bool,
  pub unicodemath:               bool,
  #[serde(with = "url_style_word")]
  pub url_style:                 UrlStyle,
  pub navigationtoc:             Option<String>,
  pub is_html:                   Option<bool>,
  pub schemadocs:                bool,
  pub split:                     bool,
  pub split_xpath:               Option<String>,
  pub split_naming:              Option<String>,
  pub xslt_parameters:           Vec<String>,
  pub graphics_svg_threshold_kb: u32,
  pub graphicimages:             bool,
  pub timestamp:                 Option<String>,
  pub icon:                      Option<String>,
  #[serde(with = "whatsout_word")]
  pub whatsout:                  Whatsout,
  pub nocache:                   bool,
  pub site:                      Option<SitePlan>,
}

/// The archive that is written: a `.zip` (an EPUB, anything) as named, a page's name with `.zip` for its extension, else
/// one named after the source (LaTeXML.pm:185-187).
pub fn archive_name(destination: Option<&str>, source: &str, epub: bool) -> String {
  match destination {
    Some(name) if epub || name.to_ascii_lowercase().ends_with(".zip") => name.to_string(),
    Some(name) => format!(
      "{}.zip",
      name.trim_end_matches(".html").trim_end_matches(".xml")
    ),
    None => {
      let stem = Path::new(source).file_stem().and_then(|stem| stem.to_str());
      let extension = if epub { "epub" } else { "zip" };
      format!("{}.{extension}", stem.unwrap_or("document"))
    },
  }
}

/// Refuse to write `file`, what `option` names, over the site's database.
pub fn keep_database(dbfile: &str, option: &str, file: &str) -> Result<(), String> {
  if pathname::resolved(dbfile) == pathname::resolved(file) {
    return Err(format!(
      "--dbfile and {option} are the same file, {file}: the site's database would be overwritten"
    ));
  }
  Ok(())
}

/// Perl's `_prepare_options`, in its order. `Err` is a refusal: Perl croaks, a front end makes it a usage error.
pub fn prepare(given: UserOptions) -> Result<Prepared, String> {
  // Every field by name, no `..`: an option without a rule below is an unused variable, which clippy refuses.
  let UserOptions {
    source,
    r#type,
    whatsin,
    whatsout,
    embed,
    preamble,
    postamble,
    destination,
    sitedirectory,
    sourcedirectory,
    format,
    verbosity,
    strict,
    comments,
    includestyles,
    perl_defaults,
    inputencoding,
    documentid,
    preload,
    paths,
    mathparse,
    numbersections,
    source_map,
    post: given_post,
    pmml,
    cmml,
    xmath,
    mathtex,
    unicodemath,
    invisibletimes,
    plane1,
    hackplane1,
    stylesheet,
    xsltparameters,
    css,
    javascript,
    defaultresources,
    icon,
    timestamp,
    schemadocs,
    split,
    splitat,
    splitpath,
    splitnaming,
    urlstyle,
    navtoc,
    dographics,
    graphics_svg_threshold_kb,
    cache,
    dbfile,
    prescan,
    scan,
  } = given;
  // L213-216 (`read`, before `_prepare_options`): the source's name can say what the input is. An `.xml` input is ours.
  let source = source.as_deref().unwrap_or_default();
  let r#type = r#type
    .filter(|t| t != "auto")
    .or_else(|| is_bibtex(source).then(|| "BibTeX".to_string()));
  let whatsin = whatsin.as_deref().map(whatsin_arg).transpose()?;
  // `--whatsin=xml` covers a core document under a name `is_xml_input` does not know (#655).
  let xml_input = is_xml_input(source) || whatsin.as_deref() == Some("xml");

  // L395-397: one spelling of the directories before anything reads them (`~/out/index.html`, `./out/index.html`; issue
  // 1006). Perl canonicalizes `paths` too (L394); ours go as given.
  let canonical = |path: Option<String>| path.map(|path| pathname::canonical(&path));
  let destination = canonical(destination);
  let sourcedirectory = canonical(sourcedirectory);
  let sitedirectory = canonical(sitedirectory);
  // (Getopt::Long's words; an empty path names no file)
  if dbfile.as_deref() == Some("") {
    return Err("Option dbfile requires an argument".to_string());
  }
  let dbfile = canonical(dbfile);

  // L399-404: a preamble or postamble implies a fragment.
  let whatsin = whatsin.unwrap_or_else(|| {
    let ambles = preamble.is_some() || postamble.is_some();
    if ambles { "fragment" } else { "document" }.to_string()
  });

  // L408-441: the format, else the destination's extension; `html` is html5 and so is what a zip holds.
  let format = match format.as_deref() {
    Some(format) => Some(format_arg(format)?),
    None => destination.as_deref().and_then(format_of_destination),
  };
  // L421-426, L433, L439: an EPUB is always an archive (the container Manifest::Epub lays out, issue 807), and a `.zip`
  // destination is one unless `whatsout` was given.
  let to_zip = |dest: &str| dest.to_ascii_lowercase().ends_with(".zip");
  let whatsout = match whatsout.as_deref().map(whatsout_arg).transpose()? {
    _ if format.as_deref().is_some_and(is_epub_format) => Whatsout::Archive,
    Some(whatsout) => Whatsout::from_cli(&whatsout).unwrap_or_default(),
    None if destination.as_deref().is_some_and(to_zip) => Whatsout::Archive,
    None if embed => Whatsout::Fragment,
    None => Whatsout::Document,
  };
  // L441: XML when nothing says a format; an archive then holds html5, as a `.zip` destination's does.
  let format = format.unwrap_or_else(|| {
    if whatsout.is_archive() {
      "html5"
    } else {
      "xml"
    }
    .to_string()
  });
  let is_web = default_stylesheet(Some(&format)).is_some();

  // L124-130: `--splitat`, `--splitpath` and `--splitnaming` split unless `--split`/`--nosplit` was given.
  let split = split.unwrap_or(splitat.is_some() || splitnaming.is_some() || splitpath.is_some());

  // L448-455: a math format, a stylesheet, a web format or an extent other than `document` implies post. Ours adds a
  // split and an XML input, which has nothing else to do, and a site's database, which post-processing keeps.
  let post = given_post.unwrap_or(
    pmml == Some(true)
      || cmml == Some(true)
      || unicodemath == Some(true)
      || stylesheet.is_some()
      || is_web
      || split
      || xml_input
      || whatsout.requires_post()
      || dbfile.is_some()
      || prescan,
  );

  // L144-145, L513-519. Perl scans, and cross-references, by default. A document is known in its site by its
  // destination, so a prescan needs one; latexmlpost files them all under an empty name.
  let scan = scan.unwrap_or(true);
  if prescan && !scan {
    return Err("Makes no sense to --prescan with scanning disabled (--noscan)".to_string());
  }
  if prescan && dbfile.is_none() {
    return Err("Cannot prescan documents (--prescan) without specifying --dbfile".to_string());
  }
  if prescan && destination.is_none() {
    return Err("Must supply --destination when using --prescan".to_string());
  }
  if !scan && dbfile.is_none() {
    return Err("Cannot cross-reference (--crossref) without --scan or --dbfile ".to_string());
  }
  if dbfile.is_some() && !post {
    return Err("Cannot use --dbfile without post-processing (--nopost)".to_string());
  }
  if let Some(dbfile) = &dbfile {
    let packed = whatsout
      .is_archive()
      .then(|| archive_name(destination.as_deref(), source, is_epub_format(&format)));
    for file in destination.iter().chain(&packed) {
      keep_database(dbfile, "--destination", file)?;
    }
  }
  let site = dbfile.map(|dbfile| SitePlan {
    dbfile,
    // (standard input has no name)
    source: pathname::file_stem(if source == "-" { "" } else { source }),
    // (the caller's, who opens the source)
    folder: None,
    prescan,
    scan,
  });

  // L466-469: the site directory's default (the destination's) is `PostDocument::new`'s, since an archive's destination
  // is only known once it is staged. L470: the source directory's is the caller's (Post.pm L727-729).

  // L472-480: `none` asks for no navigation TOC.
  let navtoc = navtoc
    .as_deref()
    .map(navigationtoc_arg)
    .transpose()?
    .filter(|style| style != "none");

  // L482, L521: `file` where Perl has `server` (OXIDIZED_DESIGN_DIVERGENCES #134).
  let url_style = match urlstyle.as_deref() {
    Some(style) => {
      let style = check_option_value("--urlstyle", style, &["server", "negotiated", "file"])?;
      UrlStyle::from_cli(&style).unwrap_or(UrlStyle::File)
    },
    None => UrlStyle::File,
  };

  // L496-510: checked only when splitting, posted or not.
  let mut split_naming = None;
  let mut split_xpath = None;
  let mut splitat_warning = None;
  if split {
    split_naming = splitnaming.as_deref().map(splitnaming_arg).transpose()?;
    split_xpath = splitpath.or_else(|| {
      let (splitat, warning) = splitat
        .as_deref()
        .map_or(("section", None), resolve_splitat);
      splitat_warning = warning;
      Some(make_splitpaths(splitat))
    });
  }

  let post = post.then(|| {
    // L543-551. An unknown format has no sheet of its own; Perl refuses it (L550).
    let stylesheet = stylesheet.or_else(|| default_stylesheet(Some(&format)).map(String::from));
    PostPlan {
      // L566-570, by OXIDIZED_DESIGN_DIVERGENCES #1093's model: on for a web format, an explicit `--post` (latexmlpost's
      // default) and an XML input with no sheet, whatever other math format is named.
      pmml: pmml
        .unwrap_or(given_post == Some(true) || is_web || (xml_input && stylesheet.is_none())),
      cmml: cmml.unwrap_or(false),
      keep_xmath: xmath.unwrap_or(false),
      stylesheet,
      destination: destination.clone(),
      source_directory: sourcedirectory.clone(),
      site_directory: sitedirectory.clone(),
      search_paths: paths.clone(),
      default_resources: defaultresources.unwrap_or(true),
      css_files: css,
      js_files: javascript,
      noinvisibletimes: invisibletimes == Some(false),
      // Post/MathML.pm L70: `--hackplane1` turns plane1 on, whatever `--noplane1` says.
      plane1: hackplane1 == Some(true) || plane1.unwrap_or(true),
      hackplane1: hackplane1.unwrap_or(false),
      mathtex: mathtex.unwrap_or(false),
      unicodemath: unicodemath.unwrap_or(false),
      url_style,
      navigationtoc: navtoc,
      // L437: an `html*` format is serialized as HTML, any other as XML.
      is_html: Some(format.starts_with("html")),
      schemadocs,
      split,
      split_xpath,
      split_naming,
      xslt_parameters: xsltparameters,
      // 0: every PDF of at most 500 KiB, raster-bearing ones included (PR 816), tries the vector-SVG converters first
      // (PERFORMANCE.md §"Vector-SVG fast path").
      graphics_svg_threshold_kb: graphics_svg_threshold_kb.unwrap_or(0),
      // L489-491: Perl's needs a destination too.
      graphicimages: dographics.unwrap_or(true),
      // LaTeXML.pm `if ($timestamp)`: `0` and empty print none.
      timestamp: timestamp.filter(|t| !t.is_empty() && t != "0"),
      icon,
      whatsout,
      // An archive is made in a directory of its own, removed once packed: a cache there serves no later run.
      nocache: whatsout.is_archive() || cache == Some(false),
      site,
    }
  });

  let document = !perl_defaults;
  Ok(Prepared {
    r#type,
    whatsin,
    xml_input,
    preamble,
    postamble,
    destination,
    sitedirectory,
    sourcedirectory,
    format,
    whatsout,
    verbosity,
    strict,
    comments,
    // OXIDIZED_DESIGN_DIVERGENCES #1080: a document loads raw `.sty`/`.cls` under ar5iv.sty's runaway limits; a
    // latexml.sty preload's `norawstyles`/`norawclasses` and limit options load after and win.
    includestyles: if document {
      Some(includestyles.unwrap_or(true))
    } else {
      includestyles.filter(|on| *on)
    },
    if_limit: document.then_some(RUNAWAY_IF_LIMIT),
    absorb_limit: document.then_some(RUNAWAY_ABSORB_LIMIT),
    inputencoding,
    documentid,
    preload,
    paths,
    mathparse,
    numbersections,
    source_map,
    split,
    splitat_warning,
    post,
  })
}

impl Prepared {
  /// Is the output an EPUB?
  pub fn is_epub(&self) -> bool { is_epub_format(&self.format) }

  /// The core's configuration, every field named: a new one is decided here. The caller sets what it alone knows
  /// (`streaming`, `source_date_epoch`, `handoff_file`, `confinement`, and `search_paths` with the input's directory).
  pub fn core_config(&self) -> Config {
    let given = |list: &[String]| (!list.is_empty()).then(|| list.to_vec());
    Config {
      verbosity:               self.verbosity,
      // The converter's `TeX` and `Box` outputs are not offered; between the other two it makes no difference.
      format:                  if self.format == "xml" {
        OutputFormat::XML
      } else {
        OutputFormat::HTML5
      },
      // LaTeXML.pm L165-194. The caller resolved an `archive` or a `directory` to its main file, a document.
      whatsin:                 match self.whatsin.as_str() {
        "math" => DataSize::Math,
        "fragment" => DataSize::Fragment,
        _ => DataSize::Document,
      },
      whatsout:                DataSize::Document,
      preamble:                self.preamble.clone(),
      postamble:               self.postamble.clone(),
      // L406: the converter preloads the BibTeX pool for it.
      mode:                    match self.r#type.as_deref() {
        Some("BibTeX") => Some(DigestionMode::BibTeX),
        Some("LaTeX") => Some(DigestionMode::LaTeX),
        _ => None,
      },
      bindings_dispatch:       Some(Rc::new(latexml_package::dispatch)),
      extra_bindings_dispatch: Some(Rc::new(latexml_contrib::dispatch)),
      preload:                 given(&self.preload),
      search_paths:            given(&self.paths),
      // `None` is off here (OXIDIZED_DESIGN #2).
      include_comments:        self.comments,
      strict:                  self.strict,
      include_styles:          self.includestyles,
      if_limit:                self.if_limit,
      absorb_limit:            self.absorb_limit,
      nomathparse:             self.mathparse.map(|on| !on),
      source_map:              self.source_map,
      inputencoding:           self.inputencoding.clone(),
      streaming:               None,
      source_date_epoch:       None,
      handoff_file:            None,
      documentid:              self.documentid.clone(),
      confinement:             None,
      post_follows:            self.post.is_some(),
      site:                    self.post.as_ref().is_some_and(|post| post.site.is_some()),
      destination_directory:   (self.destination.as_deref())
        .filter(|_| !self.post.as_ref().is_some_and(|post| post.nocache))
        .map(pathname::directory),
    }
  }
}

impl PostPlan {
  /// The options post-processing reads, every field named: a new one is decided in [`prepare`].
  pub fn options(&self) -> PostOptions<'_> {
    PostOptions {
      pmml:                      self.pmml,
      cmml:                      self.cmml,
      keep_xmath:                self.keep_xmath,
      stylesheet:                self.stylesheet.as_deref(),
      destination:               self.destination.as_deref(),
      source_directory:          self.source_directory.as_deref(),
      site_directory:            self.site_directory.as_deref(),
      search_paths:              &self.search_paths,
      default_resources:         self.default_resources,
      css_files:                 &self.css_files,
      js_files:                  &self.js_files,
      noinvisibletimes:          self.noinvisibletimes,
      plane1:                    self.plane1,
      hackplane1:                self.hackplane1,
      mathtex:                   self.mathtex,
      unicodemath:               self.unicodemath,
      url_style:                 self.url_style,
      navigationtoc:             self.navigationtoc.as_deref(),
      is_html:                   self.is_html,
      schemadocs:                self.schemadocs,
      split:                     self.split,
      split_xpath:               self.split_xpath.clone(),
      split_naming:              self.split_naming.as_deref(),
      xslt_parameters:           &self.xslt_parameters,
      graphics_svg_threshold_kb: self.graphics_svg_threshold_kb,
      graphicimages:             self.graphicimages,
      timestamp:                 self.timestamp.as_deref(),
      icon:                      self.icon.as_deref(),
      whatsout:                  self.whatsout,
      nocache:                   self.nocache,
      site:                      self.site.as_ref(),
    }
  }
}

/// The plan of a run under way, for its render workers.
impl From<&PostOptions<'_>> for PostPlan {
  fn from(options: &PostOptions) -> Self {
    let owned = |value: Option<&str>| value.map(String::from);
    PostPlan {
      pmml:                      options.pmml,
      cmml:                      options.cmml,
      keep_xmath:                options.keep_xmath,
      stylesheet:                owned(options.stylesheet),
      destination:               owned(options.destination),
      source_directory:          owned(options.source_directory),
      site_directory:            owned(options.site_directory),
      search_paths:              options.search_paths.to_vec(),
      default_resources:         options.default_resources,
      css_files:                 options.css_files.to_vec(),
      js_files:                  options.js_files.to_vec(),
      noinvisibletimes:          options.noinvisibletimes,
      plane1:                    options.plane1,
      hackplane1:                options.hackplane1,
      mathtex:                   options.mathtex,
      unicodemath:               options.unicodemath,
      url_style:                 options.url_style,
      navigationtoc:             owned(options.navigationtoc),
      is_html:                   options.is_html,
      schemadocs:                options.schemadocs,
      split:                     options.split,
      split_xpath:               options.split_xpath.clone(),
      split_naming:              owned(options.split_naming),
      xslt_parameters:           options.xslt_parameters.to_vec(),
      graphics_svg_threshold_kb: options.graphics_svg_threshold_kb,
      graphicimages:             options.graphicimages,
      timestamp:                 owned(options.timestamp),
      icon:                      owned(options.icon),
      whatsout:                  options.whatsout,
      nocache:                   options.nocache,
      site:                      options.site.cloned(),
    }
  }
}

impl Default for PostPlan {
  fn default() -> Self { PostPlan::from(&PostOptions::default()) }
}

/// An enumeration crosses JSON as its option word (`as_cli`, `from_cli`).
macro_rules! option_word {
  ($module:ident, $kind:ty) => {
    mod $module {
      use serde::{Deserialize, Deserializer, Serializer, de::Error};
      pub(super) fn serialize<S: Serializer>(value: &$kind, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(value.as_cli())
      }
      pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<$kind, D::Error> {
        let word = String::deserialize(from)?;
        <$kind>::from_cli(&word).ok_or_else(|| D::Error::custom(format!("unknown value {word}")))
      }
    }
  };
}
option_word!(url_style_word, latexml_post::crossref::UrlStyle);
option_word!(whatsout_word, latexml_post::extract::Whatsout);

/// `--format` (case-insensitive; `html` is `html5`, Config.pm L435): the formats with a sheet
/// ([`default_stylesheet`]) and `xml`. Config.pm L550 refuses an unrecognized target format too.
pub fn format_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match lower.as_str() {
    "html" => Ok("html5".to_string()),
    "html5" | "xhtml" | "xml" | "epub" | "epub3" => Ok(lower),
    _ => Err(format!(
      "unrecognized format '{raw}' (expected one of: html5, html, xhtml, xml, epub, epub3)"
    )),
  }
}

/// `--whatsin` (case-insensitive).
pub fn whatsin_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match lower.as_str() {
    "document" | "fragment" | "math" | "archive" | "directory" | "xml" => Ok(lower),
    _ => Err(format!(
      "unrecognized --whatsin '{raw}' (expected one of: document, fragment, math, archive, directory, xml)"
    )),
  }
}

/// `--whatsout` (case-insensitive), as [`Whatsout::from_cli`] knows it, so the `archive::*` variants stay in sync.
pub fn whatsout_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_ascii_lowercase();
  match Whatsout::from_cli(&lower) {
    Some(_) => Ok(lower),
    None => Err(format!(
      "unrecognized --whatsout '{raw}' (expected one of: document, fragment, math, archive)"
    )),
  }
}

/// `--navigationtoc`: lowercased, one of `navtocstyles` (Config.pm L472-480); `none` asks for none.
pub fn navigationtoc_arg(raw: &str) -> Result<String, String> {
  let lower = raw.to_lowercase();
  match lower.as_str() {
    "context" | "normal" | "none" => Ok(lower),
    _ => Err(format!("{raw} is not a recognized style of navigation TOC")),
  }
}

/// Perl `_checkOptionValue` (Config.pm L608-613): the first choice `value` is a prefix of, else a refusal naming the
/// choices.
fn check_option_value(option: &str, value: &str, choices: &[&str]) -> Result<String, String> {
  choices
    .iter()
    .find(|choice| !value.is_empty() && choice.starts_with(value))
    .map(|choice| choice.to_string())
    .ok_or_else(|| {
      format!(
        "Value for {option}, {value}, doesn't match {}",
        choices.join(", ")
      )
    })
}

/// `--splitnaming`: a naming strategy, or a prefix of one (Config.pm L507).
fn splitnaming_arg(raw: &str) -> Result<String, String> {
  check_option_value("--splitnaming", raw, &[
    "id",
    "idrelative",
    "label",
    "labelrelative",
  ])
}

/// The sectioning levels `--splitat` names, each with those above it, shallowest first (Config.pm L499-504
/// `splitancestors`).
const SPLIT_LEVELS: [&str; 5] = ["part", "chapter", "section", "subsection", "subsubsection"];

/// `--splitat` of a splitting run: a level, or a prefix of one, the shallowest (Config.pm L509
/// `_checkOptionValue`, whose hash order leaves `sub` to chance). Any other element name still splits at
/// it, with the Warning returned beside it: Perl refuses it, and `--splitpath` is its form.
fn resolve_splitat(value: &str) -> (&str, Option<String>) {
  match check_option_value("--splitat", value, &SPLIT_LEVELS) {
    Ok(level) => (
      SPLIT_LEVELS
        .iter()
        .find(|l| **l == level)
        .copied()
        .unwrap_or(value),
      None,
    ),
    Err(message) => (
      value,
      Some(format!(
        "{message}; splitting at //ltx:{value} (--splitpath='//ltx:{value}' says so)"
      )),
    ),
  }
}

/// Perl `make_splitpaths` (Config.pm L616-627): the split points of a level, those above it, and the back matter that
/// follows each.
fn make_splitpaths(splitat: &str) -> String {
  let above = |unit: &str| {
    SPLIT_LEVELS
      .iter()
      .position(|level| *level == unit)
      .map(|depth| &SPLIT_LEVELS[..depth])
  };
  // An element that is no level splits beside the levels above a section.
  let ancestors = above(splitat).unwrap_or(&SPLIT_LEVELS[..2]);
  let mut paths = Vec::new();
  for unit in std::iter::once(splitat).chain(ancestors.iter().copied()) {
    paths.push(format!("//ltx:{unit}"));
    for back in ["bibliography", "appendix", "index"] {
      let mut conditions = vec![format!("preceding-sibling::ltx:{unit}")];
      for ancestor in above(unit).unwrap_or_default() {
        conditions.push(format!("parent::ltx:{ancestor}"));
      }
      paths.push(format!("//ltx:{back}[{}]", conditions.join(" or ")));
    }
  }
  paths.join(" | ")
}

/// The format a destination's extension names (Config.pm L409-413, L431-436; `htm` and `mobi` are ours).
fn format_of_destination(destination: &str) -> Option<String> {
  let extension = Path::new(destination).extension()?.to_str()?;
  Some(match extension.to_lowercase().as_str() {
    "html" | "htm" | "zip" => "html5".to_string(),
    "epub" | "mobi" => "epub".to_string(),
    other => other.to_string(),
  })
}

fn is_epub_format(format: &str) -> bool {
  format.eq_ignore_ascii_case("epub") || format.eq_ignore_ascii_case("epub3")
}

/// Perl's `$is_bibtex` (Config.pm L24): a `.bib` file, or a `literal:@…` entry.
fn is_bibtex(source: &str) -> bool {
  let content = source.trim_start_matches("literal:");
  source.ends_with(".bib")
    || (content.len() < source.len() && content.trim_start().starts_with('@'))
}

/// An already converted core document, by its extension: `xml`, or any ending in `-xml` or `_xml`
/// (`.preprocessed-xml`, `.core_xml`; #655), as Perl's `latexmlpost` takes one.
fn is_xml_input(source: &str) -> bool {
  Path::new(source)
    .extension()
    .and_then(|e| e.to_str())
    .is_some_and(|ext| {
      let ext = ext.to_ascii_lowercase();
      ext == "xml" || ext.ends_with("-xml") || ext.ends_with("_xml")
    })
}

#[cfg(test)]
mod tests {
  use super::*;

  fn text(value: &str) -> Option<String> { Some(value.to_string()) }

  /// What no option at all comes to: the core's XML, on standard output.
  fn nothing() -> Prepared {
    Prepared {
      r#type:          None,
      whatsin:         "document".to_string(),
      xml_input:       false,
      preamble:        None,
      postamble:       None,
      destination:     None,
      sitedirectory:   None,
      sourcedirectory: None,
      format:          "xml".to_string(),
      whatsout:        Whatsout::Document,
      verbosity:       0,
      strict:          None,
      comments:        None,
      includestyles:   Some(true),
      if_limit:        Some(RUNAWAY_IF_LIMIT),
      absorb_limit:    Some(RUNAWAY_ABSORB_LIMIT),
      inputencoding:   None,
      documentid:      None,
      preload:         Vec::new(),
      paths:           Vec::new(),
      mathparse:       None,
      numbersections:  None,
      source_map:      None,
      split:           false,
      splitat_warning: None,
      post:            None,
    }
  }

  /// What post-processing with no option but `--post` comes to, less its Presentation MathML.
  fn bare() -> PostPlan {
    PostPlan {
      is_html: Some(false),
      ..PostPlan::default()
    }
  }

  /// The html5 page of `--format=html5`.
  fn html() -> PostPlan {
    PostPlan {
      pmml: true,
      stylesheet: text("embed:///LaTeXML-html5.xsl"),
      is_html: Some(true),
      ..PostPlan::default()
    }
  }

  fn posted(format: &str, post: PostPlan) -> Prepared {
    Prepared {
      format: format.to_string(),
      whatsout: post.whatsout,
      destination: post.destination.clone(),
      split: post.split,
      post: Some(post),
      ..nothing()
    }
  }

  fn html5() -> UserOptions {
    UserOptions {
      format: text("html5"),
      ..UserOptions::default()
    }
  }

  fn to(destination: &str) -> UserOptions {
    UserOptions {
      destination: text(destination),
      ..UserOptions::default()
    }
  }

  /// The section level's split points, as `118_streaming_split_parity` reads them.
  const SECTIONS: &str = "//ltx:section | //ltx:bibliography[preceding-sibling::ltx:section or parent::ltx:part or \
    parent::ltx:chapter] | //ltx:appendix[preceding-sibling::ltx:section or parent::ltx:part or parent::ltx:chapter] | \
    //ltx:index[preceding-sibling::ltx:section or parent::ltx:part or parent::ltx:chapter] | //ltx:part | \
    //ltx:bibliography[preceding-sibling::ltx:part] | //ltx:appendix[preceding-sibling::ltx:part] | \
    //ltx:index[preceding-sibling::ltx:part] | //ltx:chapter | //ltx:bibliography[preceding-sibling::ltx:chapter or \
    parent::ltx:part] | //ltx:appendix[preceding-sibling::ltx:chapter or parent::ltx:part] | \
    //ltx:index[preceding-sibling::ltx:chapter or parent::ltx:part]";

  /// One row per rule of `_prepare_options` we follow: its Config.pm line, the options given, all they come to.
  #[test]
  fn prepare_follows_perls_rules() {
    let given = UserOptions::default;
    let split = |plan: PostPlan| PostPlan {
      split: true,
      split_xpath: text(SECTIONS),
      ..plan
    };
    let rows: Vec<(&str, UserOptions, Prepared)> = vec![
      ("nothing given", given(), nothing()),
      // The source's name.
      (
        "L216 a .bib source",
        UserOptions {
          source: text("refs.bib"),
          ..given()
        },
        Prepared {
          r#type: text("BibTeX"),
          ..nothing()
        },
      ),
      (
        "L216 a literal entry",
        UserOptions {
          source: text("literal: @book{k}"),
          r#type: text("auto"),
          ..given()
        },
        Prepared {
          r#type: text("BibTeX"),
          ..nothing()
        },
      ),
      (
        "L215 a type given stands",
        UserOptions {
          source: text("literal:@book{k}"),
          r#type: text("LaTeX"),
          ..given()
        },
        Prepared {
          r#type: text("LaTeX"),
          ..nothing()
        },
      ),
      (
        "an @ in a file name is no entry",
        UserOptions {
          source: text("@paper.tex"),
          ..given()
        },
        nothing(),
      ),
      (
        "an XML input is posted, with pMML where no sheet is",
        UserOptions {
          source: text("a.core-xml"),
          ..given()
        },
        Prepared {
          xml_input: true,
          ..posted("xml", PostPlan { pmml: true, ..bare() })
        },
      ),
      (
        "whatsin=xml, any name, a sheet",
        UserOptions {
          source: text("a.data"),
          whatsin: text("XML"),
          stylesheet: text("s.xsl"),
          ..given()
        },
        Prepared {
          xml_input: true,
          whatsin: "xml".to_string(),
          ..posted("xml", PostPlan {
            stylesheet: text("s.xsl"),
            ..bare()
          })
        },
      ),
      // Core options.
      (
        "L395-397 canonical paths; L394 is not followed",
        UserOptions {
          sitedirectory: text("site/./x/.."),
          sourcedirectory: text("./src/../tex"),
          paths: vec!["a/../b".to_string()],
          ..to("./out/../site/x.html")
        },
        Prepared {
          sitedirectory: text("site"),
          sourcedirectory: text("tex"),
          paths: vec!["a/../b".to_string()],
          ..posted("html5", PostPlan {
            destination: text("site/x.html"),
            site_directory: text("site"),
            source_directory: text("tex"),
            search_paths: vec!["a/../b".to_string()],
            ..html()
          })
        },
      ),
      (
        "L144-146, L395 a site's database posts whatever the destination, and is scanned into",
        UserOptions {
          source: text("in/doc.a.tex"),
          dbfile: text("./x/../site/s.db"),
          ..to("a.xml")
        },
        posted("xml", PostPlan {
          destination: text("a.xml"),
          site: Some(SitePlan {
            dbfile:  "site/s.db".to_string(),
            source:  "doc.a".to_string(),
            folder:  None,
            prescan: false,
            scan:    true,
          }),
          ..bare()
        }),
      ),
      (
        "L144-145 the document is only scanned",
        UserOptions {
          dbfile: text("s.db"),
          prescan: true,
          scan: Some(true),
          ..to("a.xml")
        },
        posted("xml", PostPlan {
          destination: text("a.xml"),
          site: Some(SitePlan {
            dbfile:  "s.db".to_string(),
            source:  String::new(),
            folder:  None,
            prescan: true,
            scan:    true,
          }),
          ..bare()
        }),
      ),
      (
        "L144 --noscan renders from the database, and to standard output",
        UserOptions {
          dbfile: text("s.db"),
          scan: Some(false),
          ..html5()
        },
        posted("html5", PostPlan {
          site: Some(SitePlan {
            dbfile:  "s.db".to_string(),
            source:  String::new(),
            folder:  None,
            prescan: false,
            scan:    false,
          }),
          ..html()
        }),
      ),
      (
        "L144 --scan alone is the default",
        UserOptions { scan: Some(true), ..html5() },
        posted("html5", html()),
      ),
      (
        "L399-404 a preamble makes a fragment",
        UserOptions {
          preamble: text("p.tex"),
          ..given()
        },
        Prepared {
          whatsin: "fragment".to_string(),
          preamble: text("p.tex"),
          ..nothing()
        },
      ),
      (
        "L399-404 a postamble, whatsin given",
        UserOptions {
          postamble: text("p.tex"),
          whatsin: text("Document"),
          ..given()
        },
        Prepared {
          postamble: text("p.tex"),
          ..nothing()
        },
      ),
      (
        "OD #1080 off: Perl's defaults",
        UserOptions { perl_defaults: true, ..given() },
        Prepared {
          includestyles: None,
          if_limit: None,
          absorb_limit: None,
          ..nothing()
        },
      ),
      (
        "OD #1080, --noincludestyles",
        UserOptions {
          includestyles: Some(false),
          ..given()
        },
        Prepared {
          includestyles: Some(false),
          ..nothing()
        },
      ),
      (
        "the core's own options pass through",
        UserOptions {
          verbosity: -2,
          strict: Some(true),
          comments: Some(true),
          inputencoding: text("latin1"),
          documentid: text("D"),
          preload: vec!["a.sty".to_string()],
          mathparse: Some(false),
          numbersections: Some(false),
          source_map: Some(true),
          ..given()
        },
        Prepared {
          verbosity: -2,
          strict: Some(true),
          comments: Some(true),
          inputencoding: text("latin1"),
          documentid: text("D"),
          preload: vec!["a.sty".to_string()],
          mathparse: Some(false),
          numbersections: Some(false),
          source_map: Some(true),
          ..nothing()
        },
      ),
      // The format and the extent.
      (
        "L409-413 the destination's extension",
        to("x.HTM"),
        posted("html5", PostPlan {
          destination: text("x.HTM"),
          ..html()
        }),
      ),
      (
        "L412 a format given beats it",
        UserOptions {
          format: text("XML"),
          ..to("x.html")
        },
        Prepared {
          destination: text("x.html"),
          ..nothing()
        },
      ),
      (
        "an extension that names no format of ours",
        to("x.tex"),
        Prepared {
          destination: text("x.tex"),
          format: "tex".to_string(),
          ..nothing()
        },
      ),
      (
        "L435 html is html5",
        UserOptions {
          format: text("HTML"),
          ..given()
        },
        posted("html5", html()),
      ),
      (
        "L438 xhtml",
        UserOptions {
          format: text("xhtml"),
          ..given()
        },
        posted("xhtml", PostPlan {
          stylesheet: text("embed:///LaTeXML-xhtml.xsl"),
          is_html: Some(false),
          ..html()
        }),
      ),
      (
        "L421-433 a zip holds html5",
        to("x.ZIP"),
        posted("html5", PostPlan {
          destination: text("x.ZIP"),
          whatsout: Whatsout::Archive,
          nocache: true,
          ..html()
        }),
      ),
      (
        "L421 an extent given beats the zip",
        UserOptions {
          whatsout: text("math"),
          ..to("x.zip")
        },
        posted("html5", PostPlan {
          destination: text("x.zip"),
          whatsout: Whatsout::Math,
          ..html()
        }),
      ),
      (
        "a zip beats --embed",
        UserOptions { embed: true, ..to("x.zip") },
        posted("html5", PostPlan {
          destination: text("x.zip"),
          whatsout: Whatsout::Archive,
          nocache: true,
          ..html()
        }),
      ),
      (
        "L439 an EPUB is an archive, whatever the extent",
        UserOptions {
          whatsout: text("fragment"),
          ..to("x.mobi")
        },
        posted("epub", PostPlan {
          destination: text("x.mobi"),
          stylesheet: text("embed:///LaTeXML-epub3.xsl"),
          is_html: Some(false),
          whatsout: Whatsout::Archive,
          nocache: true,
          ..html()
        }),
      ),
      (
        "an archive of no named format holds html5",
        UserOptions {
          whatsout: text("archive::zip"),
          ..given()
        },
        posted("html5", PostPlan {
          whatsout: Whatsout::Archive,
          nocache: true,
          ..html()
        }),
      ),
      // Post-processing.
      (
        "L448 --nopost beats the format",
        UserOptions { post: Some(false), ..html5() },
        Prepared {
          format: "html5".to_string(),
          ..nothing()
        },
      ),
      (
        "--post turns pMML on (OD #1093)",
        UserOptions { post: Some(true), ..given() },
        posted("xml", PostPlan { pmml: true, ..bare() }),
      ),
      (
        "L449 a math format implies post; the others annotate (OD #1093)",
        UserOptions { cmml: Some(true), ..given() },
        posted("xml", PostPlan { cmml: true, ..bare() }),
      ),
      (
        "L449 UnicodeMath too",
        UserOptions {
          unicodemath: Some(true),
          ..given()
        },
        posted("xml", PostPlan { unicodemath: true, ..bare() }),
      ),
      (
        "L449 --pmml too, --nopmml does not",
        UserOptions { pmml: Some(false), ..given() },
        nothing(),
      ),
      (
        "OD #1093 a second format leaves pMML on",
        UserOptions {
          cmml: Some(true),
          mathtex: Some(true),
          xmath: Some(true),
          ..html5()
        },
        posted("html5", PostPlan {
          cmml: true,
          mathtex: true,
          keep_xmath: true,
          ..html()
        }),
      ),
      (
        "--nopmml",
        UserOptions { pmml: Some(false), ..html5() },
        posted("html5", PostPlan { pmml: false, ..html() }),
      ),
      (
        "L450 a stylesheet implies post and stands (L543)",
        UserOptions {
          stylesheet: text("s.xsl"),
          ..given()
        },
        posted("xml", PostPlan {
          stylesheet: text("s.xsl"),
          ..bare()
        }),
      ),
      (
        "L454 a fragment implies post",
        UserOptions { embed: true, ..given() },
        posted("xml", PostPlan {
          whatsout: Whatsout::Fragment,
          ..bare()
        }),
      ),
      (
        "L474-475 navtoc is lowercased",
        UserOptions {
          navtoc: text("Context"),
          ..html5()
        },
        posted("html5", PostPlan {
          navigationtoc: text("context"),
          ..html()
        }),
      ),
      (
        "L475 navtoc none",
        UserOptions {
          navtoc: text("NONE"),
          ..html5()
        },
        posted("html5", html()),
      ),
      (
        "L521 urlstyle, a prefix",
        UserOptions {
          urlstyle: text("nego"),
          ..html5()
        },
        posted("html5", PostPlan {
          url_style: UrlStyle::Negotiated,
          ..html()
        }),
      ),
      (
        "L491 --nographicimages",
        UserOptions {
          dographics: Some(false),
          ..html5()
        },
        posted("html5", PostPlan { graphicimages: false, ..html() }),
      ),
      (
        "MathML.pm L70 hackplane1 forces plane1",
        UserOptions {
          hackplane1: Some(true),
          plane1: Some(false),
          invisibletimes: Some(false),
          ..html5()
        },
        posted("html5", PostPlan {
          hackplane1: true,
          noinvisibletimes: true,
          ..html()
        }),
      ),
      (
        "--noplane1, --timestamp=0",
        UserOptions {
          plane1: Some(false),
          timestamp: text("0"),
          ..html5()
        },
        posted("html5", PostPlan { plane1: false, ..html() }),
      ),
      (
        "post's own options pass through",
        UserOptions {
          css: vec!["a.css".to_string()],
          javascript: vec!["a.js".to_string()],
          xsltparameters: vec!["A:b".to_string()],
          defaultresources: Some(false),
          icon: text("i.ico"),
          timestamp: text("May"),
          schemadocs: true,
          graphics_svg_threshold_kb: Some(7),
          cache: Some(false),
          ..html5()
        },
        posted("html5", PostPlan {
          css_files: vec!["a.css".to_string()],
          js_files: vec!["a.js".to_string()],
          xslt_parameters: vec!["A:b".to_string()],
          default_resources: false,
          icon: text("i.ico"),
          timestamp: text("May"),
          schemadocs: true,
          graphics_svg_threshold_kb: 7,
          nocache: true,
          ..html()
        }),
      ),
      // Splitting.
      (
        "L497, L510 --split, by section; it implies post (ours)",
        UserOptions { split: Some(true), ..given() },
        posted("xml", split(bare())),
      ),
      (
        "L124-130 a split* option splits; L507 a prefix",
        UserOptions {
          splitnaming: text("labelr"),
          ..html5()
        },
        posted("html5", PostPlan {
          split_naming: text("labelrelative"),
          ..split(html())
        }),
      ),
      (
        "L124-130 --nosplit stands; L496 nothing is checked then",
        UserOptions {
          split: Some(false),
          splitnaming: text("bogus"),
          splitat: text("figure"),
          ..html5()
        },
        posted("html5", html()),
      ),
      (
        "L509 a splitat prefix",
        UserOptions { splitat: text("p"), ..html5() },
        posted("html5", PostPlan {
          split_xpath: text(
            "//ltx:part | //ltx:bibliography[preceding-sibling::ltx:part] | \
             //ltx:appendix[preceding-sibling::ltx:part] | //ltx:index[preceding-sibling::ltx:part]",
          ),
          ..split(html())
        }),
      ),
      (
        "L510 a splitpath stands",
        UserOptions {
          splitpath: text("//ltx:figure"),
          splitat: text("figure"),
          ..html5()
        },
        posted("html5", PostPlan {
          split_xpath: text("//ltx:figure"),
          ..split(html())
        }),
      ),
      (
        "a split without post is still checked",
        UserOptions {
          split: Some(true),
          splitat: text("figure"),
          post: Some(false),
          ..given()
        },
        Prepared {
          split: true,
          splitat_warning: text(
            "Value for --splitat, figure, doesn't match part, chapter, section, subsection, subsubsection; splitting at \
             //ltx:figure (--splitpath='//ltx:figure' says so)",
          ),
          ..nothing()
        },
      ),
    ];
    for (rule, given, expected) in rows {
      assert_eq!(prepare(given), Ok(expected), "{rule}");
    }
  }

  /// Each refusal and its message (Perl croaks).
  #[test]
  fn prepare_refuses_what_perl_refuses() {
    let given = UserOptions::default;
    let rows = [
      (
        UserOptions {
          format: text("jats"),
          ..given()
        },
        "unrecognized format 'jats' (expected one of: html5, html, xhtml, xml, epub, epub3)",
      ),
      (
        UserOptions {
          whatsin: text("Bogus"),
          ..given()
        },
        "unrecognized --whatsin 'Bogus' (expected one of: document, fragment, math, archive, directory, xml)",
      ),
      (
        UserOptions {
          whatsout: text("bogus"),
          ..to("x.epub")
        },
        "unrecognized --whatsout 'bogus' (expected one of: document, fragment, math, archive)",
      ),
      (
        UserOptions {
          navtoc: text("Bogus"),
          ..given()
        },
        "Bogus is not a recognized style of navigation TOC",
      ),
      (
        UserOptions {
          urlstyle: text("bogus"),
          ..given()
        },
        "Value for --urlstyle, bogus, doesn't match server, negotiated, file",
      ),
      (
        UserOptions {
          splitnaming: text("bogus"),
          ..given()
        },
        "Value for --splitnaming, bogus, doesn't match id, idrelative, label, labelrelative",
      ),
      (
        UserOptions {
          split: Some(true),
          splitnaming: text(""),
          post: Some(false),
          ..given()
        },
        "Value for --splitnaming, , doesn't match id, idrelative, label, labelrelative",
      ),
      // A site's options (L516-524), a destination's extension that posts nothing notwithstanding.
      (
        UserOptions {
          prescan: true,
          scan: Some(false),
          ..to("x.xml")
        },
        "Makes no sense to --prescan with scanning disabled (--noscan)",
      ),
      (
        UserOptions { prescan: true, ..given() },
        "Cannot prescan documents (--prescan) without specifying --dbfile",
      ),
      (
        UserOptions {
          scan: Some(false),
          ..to("x.html")
        },
        "Cannot cross-reference (--crossref) without --scan or --dbfile ",
      ),
      (
        UserOptions {
          dbfile: text(""),
          ..to("x.html")
        },
        "Option dbfile requires an argument",
      ),
      (
        UserOptions {
          prescan: true,
          dbfile: text("s.db"),
          ..given()
        },
        "Must supply --destination when using --prescan",
      ),
      (
        UserOptions {
          dbfile: text("s.db"),
          post: Some(false),
          ..to("x.html")
        },
        "Cannot use --dbfile without post-processing (--nopost)",
      ),
    ];
    for (given, message) in rows {
      assert_eq!(prepare(given), Err(message.to_string()));
    }
  }

  /// A plan with every field off its default survives JSON (a render worker reads it back), and says the same as options.
  #[test]
  fn a_post_plan_survives_json_unchanged() {
    let words = |word: &str| vec![word.to_string(), "é \"x\"\n".to_string()];
    let plan = PostPlan {
      pmml:                      true,
      cmml:                      true,
      keep_xmath:                true,
      stylesheet:                text("s"),
      destination:               text("d"),
      source_directory:          text("src"),
      site_directory:            text("site"),
      search_paths:              words("p"),
      default_resources:         false,
      css_files:                 words("css"),
      js_files:                  words("js"),
      noinvisibletimes:          true,
      plane1:                    false,
      hackplane1:                true,
      mathtex:                   true,
      unicodemath:               true,
      url_style:                 UrlStyle::Negotiated,
      navigationtoc:             text("context"),
      is_html:                   Some(true),
      schemadocs:                true,
      split:                     true,
      split_xpath:               text("//x"),
      split_naming:              text("label"),
      xslt_parameters:           words("a:b"),
      graphics_svg_threshold_kb: 9,
      graphicimages:             false,
      timestamp:                 text("t"),
      icon:                      text("i"),
      site:                      Some(SitePlan {
        dbfile:  "é \"s\".db".to_string(),
        source:  "a".to_string(),
        folder:  text("dir"),
        prescan: true,
        scan:    false,
      }),
      whatsout:                  Whatsout::Fragment,
      nocache:                   true,
    };
    let json = serde_json::to_string(&plan).unwrap();
    assert_eq!(serde_json::from_str::<PostPlan>(&json).unwrap(), plan);
    assert_eq!(PostPlan::from(&plan.options()), plan);
    let default = serde_json::to_string(&PostPlan::default()).unwrap();
    assert_eq!(
      serde_json::from_str::<PostPlan>(&default).unwrap(),
      PostPlan::default()
    );
  }
}
