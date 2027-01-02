//! Graphics postprocessing.
//!
//! Port of `LaTeXML::Post::Graphics`.
//! Finds `<ltx:graphics>` elements without `imagesrc`, locates the source
//! graphic file, applies transformations (scaling, cropping, format conversion),
//! and sets the `imagesrc`, `imagewidth`, `imageheight` attributes.

use std::{
  path::{Path, PathBuf},
  sync::LazyLock,
};

use latexml_core::util::image::{GraphicContent, GraphicxOp};
use libxml::tree::Node;
use rustc_hash::FxHashMap as HashMap;

use crate::{
  document::{DocCache, PostDocument},
  processor::{ProcessResult, Processor},
  resource_cache::{Output, Proposal, Request, ResourceName},
};

mod postscript;
use postscript::{Window, read_postscript_bounding_box};

thread_local! {
  /// The most recent converter-subprocess diagnostic on this thread: the program
  /// name plus its captured stderr (or the spawn error). Surfaced into the
  /// `imageprocessing:failed_to_convert` Error so an ENVIRONMENT failure is
  /// self-explaining in the log instead of needing a strace — e.g. `gs` not
  /// installed (`could not start … No such file or directory`), an AppArmor
  /// denial (`gs: … /undefinedfilename …` while gs exits 0), or an ImageMagick
  /// policy block. Set by `run_with_timeout`, cleared per node in `process`'s
  /// worker loop, read+cleared at the Error site. Worker-thread-local — it rides
  /// the same `logger::capture`/`replay_captured` fold to the main thread as the
  /// Error itself.
  static LAST_CONVERTER_DIAG: std::cell::RefCell<Option<String>> =
    const { std::cell::RefCell::new(None) };
}

/// Record (overwrite) the latest converter diagnostic on this thread.
fn record_converter_diag(msg: String) { LAST_CONVERTER_DIAG.with(|c| *c.borrow_mut() = Some(msg)); }

/// Take (read + clear) this thread's latest converter diagnostic.
fn take_converter_diag() -> Option<String> { LAST_CONVERTER_DIAG.with(|c| c.borrow_mut().take()) }

/// Why a converter gave no image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoImage {
  /// It could not be started: not installed.
  NotStarted,
  /// It ran and failed, or ran out of time.
  Failed,
}

/// Whether a converter child, between fork and exec, has lost the process that spawned it: its parent is no
/// longer `spawner`. Comparing against PID 1 instead is wrong where the spawner is PID 1 (a container's entrypoint)
/// and where a subreaper adopts orphans.
#[cfg(target_os = "linux")]
fn reparented(spawner: libc::pid_t, parent_now: libc::pid_t) -> bool { parent_now != spawner }

/// Whether `path` names an existing file or directory this conversion may read: a confined one asks only inside its
/// roots, never the file system first (`pathname::read_allowed`).
fn readable(path: &str) -> bool {
  latexml_core::util::pathname::read_allowed(path) && Path::new(path).exists()
}

/// Program name for the ImageMagick CLI delegate. On Windows, `convert.exe`
/// is the system FAT→NTFS conversion utility in `System32`, which shadows
/// ImageMagick's legacy name — invoking bare `convert` there runs the wrong
/// program. ImageMagick 7's unified `magick` front-end accepts the same
/// argument syntax, so use it on Windows. Unix keeps `convert` (matching
/// Perl's Image::Magick-era delegate chain and ImageMagick 6 installs).
fn im_convert_program() -> &'static str { if cfg!(windows) { "magick" } else { "convert" } }

/// Program name for the Ghostscript CLI delegate. Unix installs `gs`.
/// Windows Ghostscript ships the console binary as `gswin64c.exe`
/// (32-bit: `gswin32c.exe`), MiKTeX bundles its own as `mgs.exe`, and
/// TeX Live for Windows bundles one behind the `rungs.exe` wrapper
/// (`tlpkg/tlgs`, same CLI) on the same bin dir as `kpsewhich` — so a
/// TL-only box still gets a working EPS/PS chain with no extra install.
/// Probed once per process, in that order, falling back to `gs` so a
/// failure surfaces as the usual could-not-start converter diagnostic.
fn gs_program() -> &'static str {
  if cfg!(windows) {
    // `which` applies the platform's own lookup rules (PATHEXT, so `.exe`/
    // `.bat`/`.cmd` all resolve) — the same crate + semantics the kpathsea
    // backend uses to find `kpsewhich`.
    static GS: LazyLock<&'static str> = LazyLock::new(|| {
      ["gswin64c", "gswin32c", "mgs", "rungs"]
        .into_iter()
        .find(|candidate| which::which(candidate).is_ok())
        .unwrap_or("gs")
    });
    *GS
  } else {
    "gs"
  }
}

/// Map a graphics-converter executable to a "what to install" hint, so a
/// "not installed" diagnostic tells the user how to fix it rather than just
/// naming a missing binary. Covers the optional tools the graphics cascade
/// shells out to — none are bundled; the host TeX/graphics ecosystem provides
/// them. Returns `None` for an unrecognized program (no hint appended).
/// The Windows Ghostscript aliases (`gswin64c`/`gswin32c`/`mgs`/`rungs`, from
/// `gs_program`) map to the same Ghostscript hint.
fn missing_tool_hint(prog: &str) -> Option<&'static str> {
  Some(match prog {
    "gs" | "gswin64c" | "gswin32c" | "mgs" | "rungs" => {
      "install Ghostscript (apt `ghostscript`, brew `ghostscript`) for PDF/PostScript conversion"
    },
    "mutool" => "install MuPDF (apt `mupdf-tools`, brew `mupdf-tools`) for fast PDF rendering",
    "pdftocairo" | "pdftoppm" => {
      "install Poppler (apt `poppler-utils`, brew `poppler`) for vector-SVG PDF conversion"
    },
    "convert" | "magick" => {
      "install ImageMagick (apt `imagemagick`, brew `imagemagick`) for raster image conversion"
    },
    "dvisvgm" => {
      "install dvisvgm (apt `dvisvgm`, brew `texlive`) for vector-SVG LaTeX-image output"
    },
    "dvipng" => "install dvipng (apt `dvipng`, brew `texlive`) for raster LaTeX-image output",
    "latex" | "pdflatex" | "kpsewhich" | "tftopl" => {
      "install TeX Live (apt `texlive-latex-base`, brew `texlive` / MacTeX) — the TeX ecosystem \
       must be present at runtime"
    },
    _ => return None,
  })
}

// Diagnostic emission: `Error!` (and friends) live in
// `crate::diag` and are exposed crate-wide via `#[macro_use] pub mod
// diag;` in `lib.rs`. They emit harness-compatible structured Error
// lines (`Error:<class>:<object> <msg>`) matching what
// `latexml_core::common::error::Error!` produces.

// Process-once cached env var (see WISDOM #56 — getenv hot-path race).
// Parsed-and-validated at init: only positive integer values are
// honored; everything else (unset, empty, "0", malformed) leaves
// `SVG_CONVERT_TIMEOUT_SECS` at None and the caller falls back to the
// 15-second default in `svg_convert_timeout_secs`.
static SVG_CONVERT_TIMEOUT_SECS: LazyLock<Option<u64>> = LazyLock::new(|| {
  std::env::var("LATEXML_SVG_CONVERT_TIMEOUT_SECS")
    .ok()
    .and_then(|s| s.parse::<u64>().ok())
    .filter(|&n| n > 0)
});

/// An SVG's lengths are CSS px, 96 to the inch.
const SVG_PPI: (f64, f64) = (96.0, 96.0);

/// A size in whole pixels as the sizes a graphic's options are applied to.
fn exact((width, height): (u32, u32)) -> (f64, f64) { (width.into(), height.into()) }

/// Wall-clock timeout for the `convert` (ImageMagick / gs) subprocess.
/// Defaults to 60 s; override via `LATEXML_CONVERT_TIMEOUT_SECS`. Same
/// pattern as `SVG_CONVERT_TIMEOUT_SECS` — see WISDOM #56.
static CONVERT_TIMEOUT_SECS: LazyLock<Option<u64>> = LazyLock::new(|| {
  std::env::var("LATEXML_CONVERT_TIMEOUT_SECS")
    .ok()
    .and_then(|s| s.parse::<u64>().ok())
    .filter(|&n| n > 0)
});

/// Properties for a graphics file type.
#[derive(Debug, Clone)]
pub struct TypeProperties {
  pub destination_type: Option<String>,
  pub transparent:      bool,
  pub prescale:         bool,
  pub ncolors:          Option<String>,
  pub quality:          Option<u32>,
  pub unit:             String,
  pub raster:           Option<bool>,
  pub autocrop:         bool,
  pub desirability:     u32,
}

impl Default for TypeProperties {
  fn default() -> Self {
    TypeProperties {
      destination_type: None,
      transparent:      false,
      prescale:         false,
      ncolors:          None,
      quality:          None,
      unit:             "pixel".to_string(),
      raster:           None,
      autocrop:         false,
      desirability:     0,
    }
  }
}

/// One conversion to run (phase 2 of [`Graphics::process`]).
#[derive(Clone)]
struct ConvertJob {
  job_id:       usize,
  source:       String,
  /// What is shown where no converter reads `source`.
  stand_ins:    Vec<StandIn>,
  /// The source's content digest, read at planning: the cache keys come from it.
  digest:       Option<crate::graphics_cache::SourceDigest>,
  page:         Option<u32>,
  rel_dest:     String,
  abs_dest_str: String,
  /// `(rel_svg, abs_svg_str)` when the image may be an SVG: a
  /// `vector` render, or a stand-in that is one.
  svg_paths:    Option<(String, String)>,
  /// Whether the worker should first attempt the vector-SVG path and only
  /// fall back to the raster `convert` path on failure.
  vector:       bool,
  /// A web-native raster that only needs its pixels cropped or turned:
  /// copied to `abs_dest_str` rather than converted.
  copy_source:  bool,
  /// The ops to apply to the raster's pixels ([`Graphics::physical_ops`]).
  ops:          Vec<GraphicxOp>,
  /// The part of a PostScript file `ops` keeps ([`Graphics::postscript_window`]).
  window:       Option<Window>,
  /// The density the source is rendered at ([`Graphics::raster_density_for_source`]), read once for the render, its
  /// cache key and the crop.
  density:      u32,
  /// The raster's pixels per inch, x and y: a drawn source's (PDF, PostScript by content) render density, a raster's
  /// own resolution (72 dpi when it states none, as pdfTeX takes it).
  ppi:          (f64, f64),
  /// The scaling ops (`width`, `height`, `scale`) a vector render's root `width`/`height` are set by, at `dpi`
  /// ([`Graphics::size_svg`]); empty when the render keeps its own size.
  sizing:       Vec<GraphicxOp>,
  dpi:          u32,
}

/// Another file of a graphic's name, with what the options and its own density make of it ([`ConvertJob`]).
#[derive(Clone)]
struct StandIn {
  source: String,
  ops:    Vec<GraphicxOp>,
  ppi:    (f64, f64),
}

impl StandIn {
  /// Whether the file is drawn, not copied, to make `job`'s image ([`Graphics::show_stand_in`]).
  fn needs_a_converter(&self, job: &ConvertJob) -> bool {
    let ext = ext_from_path(&self.source);
    (ext != "svg" || job.svg_paths.is_none()) && ext != ext_from_path(&job.abs_dest_str)
  }
}

/// What a conversion produced.
#[derive(Clone)]
struct ConvertOutcome {
  job_id:   usize,
  /// Path to write into `imagesrc`; `None` if both convert and copy-fallback failed.
  imagesrc: Option<String>,
  /// Raw (pre-transform) dimensions read from whichever file we ended up
  /// with; after a crop, the cropped size (still before any turn).
  raw_dims: Option<(f64, f64)>,
  /// The pixels per inch of `raw_dims`: the job's `ppi` for a raster, 96 for an SVG's CSS px.
  ppi:      (f64, f64),
}

/// What phase 3 of [`Graphics::process`] does for one `ltx:graphics` node.
enum Plan {
  /// Apply the fallback on the main thread.
  NotFound { idx: usize, graphic: String },
  /// Point at a copy of the source (cheap, on the main thread).
  Copy {
    idx:     usize,
    source:  String,
    options: String,
    /// The copy's destination, relative to the destination directory.
    rel:     String,
    /// Whether this page makes the copy (no earlier page of this process did).
    copy:    bool,
  },
  /// Point at a conversion's outcome (run in parallel, or an earlier page's).
  Convert {
    idx:     usize,
    options: String,
    job_id:  usize,
  },
}

/// The directories a page's images are placed by ([`Graphics::page_dirs`]).
struct PageDirs {
  search_paths: Vec<String>,
  source_dir:   String,
  dest_dir:     String,
  site_dir:     String,
  /// The page's destination directory, whose cache store holds its names (`None`: in memory).
  cache_dir:    Option<String>,
}

/// Phase 1 of [`Graphics::process`] ([`Graphics::plan_page`]).
struct PagePlan {
  plans: Vec<Plan>,
  /// The conversions this page runs.
  jobs:  Vec<ConvertJob>,
  /// The outcomes an earlier page's conversions produced.
  known: Vec<ConvertOutcome>,
}

/// What one `ltx:graphics` node needs ([`Graphics::describe`]).
enum NodeDesc {
  NotFound(String),
  Copy {
    source:  String,
    options: String,
    request: Box<Request>,
  },
  Convert(Box<ConvertDesc>),
}

/// A node whose image is converted, or a raster whose pixels change (cropped, turned).
struct ConvertDesc {
  source:           String,
  /// The candidates after it.
  others:           Vec<String>,
  options:          String,
  digest:           Option<crate::graphics_cache::SourceDigest>,
  page:             Option<u32>,
  needs_conversion: bool,
  ops:              Vec<GraphicxOp>,
  /// Whether the source is drawn (PDF or PostScript by its content, else a `unit: "point"` type), so its pixels are the
  /// render density's.
  drawn:            bool,
  /// Whether the vector-SVG path is tried first ([`ConvertJob::vector`]).
  vector:           bool,
  /// The scaling ops a vector render's root is sized by ([`ConvertJob::sizing`]).
  sizing:           Vec<GraphicxOp>,
  request:          Request,
}

impl NodeDesc {
  fn request(&self) -> Option<&Request> {
    match self {
      NodeDesc::NotFound(_) => None,
      NodeDesc::Copy { request, .. } => Some(request.as_ref()),
      NodeDesc::Convert(desc) => Some(&desc.request),
    }
  }
}

/// The run's resource names ([`crate::resource_cache`] over Perl's document cache, which every split page shares,
/// `Post.pm` L192-200, L687-690, persisted as `LaTeXML-oxide.cache`) and what this process did with them. Per page,
/// Ch1 and Ch2 each wrote `x1.svg` (issue 995).
#[derive(Default)]
struct ResourceNames {
  /// Perl's `resource_prefix` (`x` unless set).
  prefix:    Option<String>,
  /// The run's cache ([`Graphics::with_doc_cache`]), else each page's own.
  cache:     Option<DocCache>,
  /// (destination directory, key) → the name planned before the render ([`Graphics::plan_names`]); a render worker
  /// gets the parent's.
  planned:   HashMap<(String, String), ResourceName>,
  /// The planned pages' requests, not named yet.
  pending:   Vec<PendingPage>,
  /// Whether the run named its images before the render, so a name handed out while rendering is a gap.
  planning:  bool,
  /// (destination directory, destination) → the URL a copy took once this process copied it.
  copies:    HashMap<(String, String), String>,
  /// (destination directory, destination) → the conversion made into it, and its outcome once it succeeded in this
  /// process: Perl's `cacheLookup($key)` reuses a converted image on every later page (`Post/Graphics.pm` L249-260).
  converted: HashMap<(String, String), (ConvertJob, Option<ConvertOutcome>)>,
  /// Source → its content digest, read once per run.
  digests:   HashMap<String, Option<crate::graphics_cache::SourceDigest>>,
}

/// A planned page: its cache, its directories and the requests that name its images.
struct PendingPage {
  cache:    DocCache,
  dirs:     PageDirs,
  requests: Vec<Request>,
}

impl ResourceNames {
  fn digest(&mut self, source: &str) -> Option<crate::graphics_cache::SourceDigest> {
    self
      .digests
      .entry(source.to_string())
      .or_insert_with(|| Graphics::digest_file_content(source))
      .clone()
  }
}

/// Graphics post-processor.
///
/// Port of `LaTeXML::Post::Graphics`.
pub struct Graphics {
  name:             String,
  dpi:              Option<u32>,
  magnify:          f64,
  zoomout:          f64,
  trivial_scaling:  bool,
  graphics_types:   Vec<String>,
  type_properties:  HashMap<String, TypeProperties>,
  background:       String,
  /// Vector-SVG path for PDF graphics. When > 0, PDFs under this many KB are
  /// first attempted via the vector converters (mutool, then pdftocairo);
  /// 0 (the default) does so for PDFs up to 500 KiB (`should_try_svg_path`).
  /// Either way the raster (`convert`/`gs` → PNG) path takes over on
  /// failure, timeout, oversized output or an enlarged raster (OD #1034).
  /// Tracks upstream brucemiller/LaTeXML#902.
  svg_threshold_kb: u32,
  /// Whether conversions may be served from the shared, host-persistent
  /// graphics cache. Threaded explicitly (rather than read from a global)
  /// so a caller can guarantee its conversions actually run — see
  /// [`crate::graphics_cache::CachePolicy`] and `with_cache_policy`.
  cache_policy:     crate::graphics_cache::CachePolicy,
  names:            ResourceNames,
}

impl Graphics {
  // 120 dpi: a compromise between Perl's `$DPI = 100`
  // (Util/Image.pm:37) and our prior 150. Empirically (1910.01256
  // measured 2026-05-12) the dominant graphics-phase cost is vector
  // primitive iteration in matplotlib/pgfplots PDFs, NOT pixel count
  // — so density 100..150 produce near-identical wall on those
  // papers. 120 keeps text and thin strokes legible on hidpi displays
  // (Retina 144-192 dpi target) while shaving ~20-30% off the output
  // PNG byte count.
  // Override via `LATEXML_RASTER_DENSITY=<dpi>` for explicit control.
  const DEFAULT_RASTER_DENSITY: u32 = 120;
  const MAX_RASTER_DIMENSION_PX: u32 = 2048;

  pub fn new(dpi: Option<u32>, trivial_scaling: bool) -> Self {
    let mut type_properties = HashMap::default();

    // Default type properties matching Perl.
    // `.epsi` (EPS Interchange — EPS with optional embedded TIFF
    // preview, e.g. HIGZ / CERN PAW output) and `.epsf` are EPS
    // variants browsers can't render natively but `gs` rasterises
    // identically to plain `.eps`. SURPASS-PERL: Perl LaTeXML also
    // omits these from its type_properties so the files were copied
    // verbatim and rendered as broken images. Witness:
    // hep-ph0608319 Fig 1 (refit_av_extra.epsi, HIGZ 1.29/04 output).
    // `unit: "point"`: drawn, so a crop is cut at the render density (2011.13011).
    for ext in &["ai", "pdf", "ps", "eps", "epsi", "epsf"] {
      type_properties.insert(ext.to_string(), TypeProperties {
        destination_type: Some("png".to_string()),
        transparent: true,
        prescale: true,
        ncolors: Some("400%".to_string()),
        quality: Some(90),
        unit: "point".to_string(),
        ..Default::default()
      });
    }
    for ext in &["jpg", "jpeg"] {
      type_properties.insert(ext.to_string(), TypeProperties {
        destination_type: Some(ext.to_string()),
        ncolors: Some("400%".to_string()),
        unit: "pixel".to_string(),
        ..Default::default()
      });
    }
    type_properties.insert("gif".to_string(), TypeProperties {
      destination_type: Some("gif".to_string()),
      transparent: true,
      ncolors: Some("400%".to_string()),
      unit: "pixel".to_string(),
      ..Default::default()
    });
    type_properties.insert("png".to_string(), TypeProperties {
      destination_type: Some("png".to_string()),
      transparent: true,
      ncolors: Some("400%".to_string()),
      unit: "pixel".to_string(),
      ..Default::default()
    });
    type_properties.insert("svg".to_string(), TypeProperties {
      destination_type: Some("svg".to_string()),
      raster: Some(false),
      desirability: 11,
      ..Default::default()
    });

    Graphics {
      name: "Graphics".to_string(),
      dpi,
      magnify: 1.0,
      zoomout: 1.0,
      trivial_scaling,
      graphics_types: vec![
        "svg",
        "png",
        "gif",
        "jpg",
        "jpeg",
        "eps",
        "epsi",
        "epsf",
        "ps",
        "postscript",
        "ai",
        "pdf",
      ]
      .into_iter()
      .map(String::from)
      .collect(),
      type_properties,
      background: "#FFFFFF".to_string(),
      svg_threshold_kb: 0,
      cache_policy: crate::graphics_cache::CachePolicy::default(),
      names: ResourceNames::default(),
    }
  }

  /// Name generated resources `<prefix>N` instead of `xN` (Perl's `resource_prefix` option, `Post.pm` L195).
  #[must_use]
  pub fn with_resource_prefix(mut self, prefix: &str) -> Self {
    self.names.prefix = Some(prefix.to_string());
    self
  }

  /// Choose whether conversions may be served from the shared,
  /// host-persistent graphics cache. Defaults to
  /// [`CachePolicy::Shared`](crate::graphics_cache::CachePolicy::Shared).
  ///
  /// Pass [`CachePolicy::Bypass`](crate::graphics_cache::CachePolicy::Bypass)
  /// when the conversion *itself* is what matters — e.g. a test asserting
  /// on how many converter subprocesses ran, which a cache hit would
  /// silently satisfy without running any. The builder returns `self` so
  /// it composes with `Graphics::new(...)`.
  #[must_use]
  pub fn with_cache_policy(mut self, policy: crate::graphics_cache::CachePolicy) -> Self {
    self.cache_policy = policy;
    self
  }

  /// Enable the vector-SVG path for PDFs under `kb` KB. When `kb == 0`
  /// (default), the SVG path is fully disabled and all PDFs go through
  /// ImageMagick `convert`. The builder returns `self` so it composes with
  /// `Graphics::new(...)`.
  pub fn with_svg_threshold_kb(mut self, kb: u32) -> Self {
    self.svg_threshold_kb = kb;
    self
  }

  /// The graphics source files for a node: the one to show, then those that stand in where it can't be converted. A
  /// confined conversion looks only inside its roots ([`readable`]).
  ///
  /// Port of `Graphics::findGraphicFile`, which picks by desirability; here the engine's `candidates` are shown in its
  /// own order (`image::graphic_files`: the file it measured, and TeX takes; OD #1188). A file `ours` names (an earlier
  /// run's output in the destination) comes after every other (OD #1157 (7)).
  fn find_graphic_files(
    &self,
    node: &Node,
    dirs: &PageDirs,
    ours: &dyn Fn(&str) -> bool,
  ) -> Vec<String> {
    let Some(source) = node.get_attribute("graphic") else {
      return Vec::new();
    };
    let search_paths = &dirs.search_paths;

    // The candidates are relative to the source directory; a document moved since is searched for.
    if let Some(candidates) = node.get_attribute("candidates") {
      let found = candidates
        .split(',')
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .filter_map(|path| {
          std::iter::once(&dirs.source_dir)
            .filter(|_| Path::new(path).is_relative())
            .filter(|dir| !dir.is_empty())
            .map(|dir| format!("{dir}/{path}"))
            .chain(std::iter::once(path.to_string()))
            // (an empty folder is the working directory, tried above, never "/")
            .chain(
              search_paths
                .iter()
                .filter(|dir| !dir.is_empty())
                .map(|dir| format!("{dir}/{path}")),
            )
            .find(|path| readable(path))
        })
        .map(PathBuf::from);
      let options = node.get_attribute("options").unwrap_or_default();
      let files = latexml_core::util::image::graphic_files(found, &options, false);
      if files
        .first()
        .is_some_and(|file| latexml_core::util::image::is_graphic(file))
      {
        let mut files: Vec<String> = files
          .iter()
          .map(|file| file.to_string_lossy().into_owned())
          .collect();
        files.sort_by_key(|file| ours(file));
        return files;
      }
    }
    self
      .search_graphic_file(&source, search_paths, ours)
      .into_iter()
      .collect()
  }

  /// The best file for the graphic `source` in the search paths, by desirability (Perl `findGraphicFile`): for a node
  /// whose `candidates` name no graphic.
  fn search_graphic_file(
    &self,
    source: &str,
    search_paths: &[String],
    ours: &dyn Fn(&str) -> bool,
  ) -> Option<String> {
    // Search for the file in search paths
    let path = Path::new(source);
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or(source);
    let dir = path.parent().and_then(|p| p.to_str()).unwrap_or("");

    let file_base = if dir.is_empty() {
      name.to_string()
    } else {
      format!("{}/{}", dir, name)
    };

    // Try each type in search paths
    let mut best_desirability = (false, -1);
    let mut best_path: Option<String> = None;

    let types: Vec<String> = self
      .graphics_types
      .iter()
      .flat_map(|t| vec![t.clone(), t.to_uppercase()])
      .collect();

    // (an empty folder is the working directory, never "/")
    let within = |dir: &str, name: &str| {
      if dir.is_empty() {
        name.to_string()
      } else {
        format!("{dir}/{name}")
      }
    };
    for search_path in search_paths {
      // Try without extension first (source might already have one)
      let candidate = within(search_path, source);
      if readable(&candidate) {
        let ext = Path::new(&candidate)
          .extension()
          .and_then(|e| e.to_str())
          .unwrap_or("")
          .to_lowercase();
        let props = self.type_properties.get(&ext);
        let d = (
          !ours(&candidate),
          props.map(|p| p.desirability as i32).unwrap_or(5),
        );
        if d > best_desirability {
          best_desirability = d;
          best_path = Some(candidate);
        }
      }
      // Try each extension
      for ext in &types {
        let candidate = within(search_path, &format!("{file_base}.{ext}"));
        if readable(&candidate) {
          let props = self.type_properties.get(&ext.to_lowercase());
          let d = props.map(|p| p.desirability as i32).unwrap_or(0);
          let is_same_type = props
            .and_then(|p| p.destination_type.as_ref())
            .map(|dt| dt == &ext.to_lowercase())
            .unwrap_or(false);
          let desirability = (!ours(&candidate), if is_same_type { 10 } else { d });
          if desirability > best_desirability {
            best_desirability = desirability;
            best_path = Some(candidate);
          }
        }
      }
    }
    if best_path.is_some() {
      return best_path;
    }

    // kpathsea-parity casefold fallback (`texmf_casefold_search`, default ON
    // since TL2018): pdflatex finds `images/NLPOptNet.jpg` even when the
    // file on disk is `images/NLPOPtNet.jpg`, so an author case-typo that
    // builds fine on arXiv must not lose the figure here (witness
    // 2605.00260, Figure 1). Like kpathsea, this fires only AFTER every
    // exact search misses; only the filename component is folded, and an
    // ambiguous directory (two case-variants) refuses to guess.
    for sp in std::iter::once(String::new()).chain(search_paths.iter().cloned()) {
      let cand = within(&sp, source);
      if let Some(found) = Self::casefold_resolve(&cand, source) {
        Info!(
          "graphics",
          "casefold",
          "Graphic '{}' resolved case-insensitively to '{}' (kpathsea casefold parity)",
          source,
          found
        );
        return Some(found);
      }
    }
    None
  }

  /// Case-insensitive filename resolution within the path's directory.
  /// Returns the unique match, or None when absent or ambiguous. Confined, the match is judged as the system opens it
  /// (`lsec.png` for `LSEC.png`, a link out of the folder): a refused one is the graphic `source`'s refusal.
  fn casefold_resolve(path: &str, source: &str) -> Option<String> {
    if !latexml_core::util::pathname::read_allowed(path) {
      return None;
    }
    let p = Path::new(path);
    if p.exists() {
      return Some(path.to_string());
    }
    let parent = match p.parent() {
      Some(d) if !d.as_os_str().is_empty() => d,
      _ => Path::new("."),
    };
    let want = p.file_name()?.to_str()?;
    let mut hit: Option<String> = None;
    for entry in std::fs::read_dir(parent).ok()? {
      let entry = entry.ok()?;
      let name = entry.file_name();
      let Some(name) = name.to_str() else { continue };
      if name.eq_ignore_ascii_case(want) && entry.path().is_file() {
        if hit.is_some() {
          return None; // ambiguous — never guess between case-variants
        }
        hit = Some(entry.path().to_string_lossy().to_string());
      }
    }
    if hit
      .as_deref()
      .is_some_and(|hit| !latexml_core::util::pathname::read_allowed(hit))
    {
      latexml_core::util::pathname::refuse(source);
      return None;
    }
    hit
  }

  /// Set the image source attributes on a graphics node.
  ///
  /// Port of `Graphics::setGraphicSrc`.
  fn set_graphic_src(node: &mut Node, src: &str, width: Option<u32>, height: Option<u32>) {
    // A `:` in the first segment reads as a URL scheme (`png:c.svg` from a source's `png:c.pdf`): led by `./`, the file.
    let src = match src.split('/').next() {
      Some(first) if first.contains(':') => format!("./{src}"),
      _ => src.to_string(),
    };
    node.set_attribute("imagesrc", &src).ok();
    // HTML width/height are in pixels (unitless)
    if let Some(w) = width {
      node.set_attribute("imagewidth", &w.to_string()).ok();
    }
    if let Some(h) = height {
      node.set_attribute("imageheight", &h.to_string()).ok();
    }
    // Set aspect ratio class
    if let (Some(w), Some(h)) = (width, height) {
      let class = if w as f64 > 1.24 * h as f64 {
        "ltx_img_landscape"
      } else if h as f64 > 1.24 * w as f64 {
        "ltx_img_portrait"
      } else {
        "ltx_img_square"
      };
      let existing = node.get_attribute("class").unwrap_or_default();
      let new_class = if existing.is_empty() {
        class.to_string()
      } else {
        format!("{} {}", existing, class)
      };
      node.set_attribute("class", &new_class).ok();
      // brucemiller/LaTeXML#2392: also emit the REQUESTED aspect ratio explicitly.
      // The coarse `ltx_img_{square,portrait,landscape}` bucket is enough to pick a
      // flex layout, but the flex CSS caps `max-width`, changing the width and not
      // the height — so a square picture renders as a vertical ellipsoid. An
      // `aspect-ratio:W/H` on the img lets a width-only cap (paired with
      // `height:auto` in the flex rules) preserve the ratio, and the *requested*
      // ratio (from `\includegraphics`), not the file's. Beyond Perl 0.8.8, which
      // emits no aspect-ratio (OXIDIZED_DESIGN #139).
      let ar = format!("aspect-ratio:{w}/{h}");
      let cssstyle = match node.get_attribute("cssstyle") {
        Some(s) if !s.is_empty() => format!("{s};{ar}"),
        _ => ar,
      };
      node.set_attribute("cssstyle", &cssstyle).ok();
    }
  }

  /// Find graphicspath from processing instructions.
  fn find_graphics_paths(&self, doc: &PostDocument) -> Vec<String> {
    // Perl `Post/Graphics.pm:91`:
    //   [map { pathname_canonical($_) }
    //    $self->findGraphicsPaths($doc), $doc->getSearchPaths]
    // — the search paths are the union of graphicspath PIs PLUS the
    // document's own search paths (typically the source directory). The
    // prior Rust port included only the PI half, which left every paper
    // with raw `.ps`/`.eps`/etc. files in the source directory (and no
    // explicit `\graphicspath{...}`) emitting `Error:expected:source`
    // for every figure, even though the source files are present.
    // Driver: astro-ph0002170 (8 .ps figures in the zip, all "not found").
    use std::sync::LazyLock;
    static GRAPHICSPATH_RE: LazyLock<regex::Regex> =
      LazyLock::new(|| regex::Regex::new(r#"^\s*graphicspath\s*=\s*[\"'](.*?)[\"']\s*$"#).unwrap());
    let mut paths = Vec::new();
    for pi in doc.findnodes("//processing-instruction('latexml')") {
      let text = pi.get_content();
      if let Some(cap) = GRAPHICSPATH_RE.captures(&text)
        && latexml_core::util::pathname::search_dir_allowed(&cap[1], &cap[1])
      {
        paths.push(cap[1].to_string());
      }
    }
    paths.extend(doc.get_search_paths().iter().cloned());
    paths
  }

  /// Read a named parameter from processing instructions ([`document_parameter`]).
  fn get_parameter(&self, doc: &PostDocument, param: &str) -> Option<f64> {
    document_parameter(doc, param)
  }

  /// The pixels per inch a size is shown at: DPI × magnify / zoomout, each from the document's processing
  /// instructions (set by latexml.sty), else the processor's (Perl `transformGraphic`, `Post/Graphics.pm` L232-236).
  /// DPI defaults to the CSS inch's 96 px (OXIDIZED_DESIGN_DIVERGENCES #1189; Perl `$DPI = 100`, Util/Image.pm:37).
  fn effective_dpi(&self, doc: &PostDocument) -> u32 {
    let dpi = self
      .get_parameter(doc, "DPI")
      .map(|v| v as u32)
      .or(self.dpi)
      .unwrap_or(96);
    let magnify = self.get_parameter(doc, "magnify").unwrap_or(self.magnify);
    let zoomout = self.get_parameter(doc, "zoomout").unwrap_or(self.zoomout);
    ((dpi as f64) * magnify / zoomout) as u32
  }

  /// Read image dimensions using imagesize crate.
  /// Returns (width, height) in pixels.
  fn read_image_dimensions(path: &str) -> Option<(u32, u32)> {
    match imagesize::size(path) {
      Ok(dim) => Some((dim.width as u32, dim.height as u32)),
      Err(_) => None,
    }
  }

  /// Read a *source* graphic's intrinsic dimensions, dispatching on type.
  ///
  /// Port of Perl `Util/Image.pm:image_size` (L86-97), which sizes ANY
  /// supported source type — there Image::Magick covers SVG. The
  /// `imagesize` crate is raster-only, so SVG dispatches to
  /// `read_svg_dimensions` (already the SVG-dims reader on the PDF→SVG
  /// convert path). Without this, a web-native SVG going through the
  /// trivial-copy path got NO imagewidth/imageheight and rendered at
  /// intrinsic size, ignoring `\includegraphics[width=…]` (issue 498).
  fn read_source_dimensions(path: &str) -> Option<(u32, u32)> {
    let is_svg = Path::new(path)
      .extension()
      .and_then(|e| e.to_str())
      .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if is_svg {
      Self::read_svg_dimensions(path)
    } else {
      Self::read_image_dimensions(path)
    }
  }

  /// Apply the graphicx options to a measured pixel size.
  ///
  /// Delegates to the shared algebra in `latexml_core::util::image` — the port
  /// of Perl `image_graphicx_size` (`Util/Image.pm` L221-256) — so the pixel
  /// count written into the HTML and the box the engine reserved come from one
  /// implementation. Pixel space, hence `DPI/72.27` per bp and Perl's `ceil` at
  /// each step.
  ///
  /// Two behaviours changed when this stopped being its own implementation, both
  /// toward Perl:
  ///
  /// * **Option values now go through `to_bp` first.** The local parser stripped
  ///   a `pt` suffix and used the number as-is, skipping Perl's pt->bp step, so
  ///   every explicit size came out up to one pixel wider than the engine's box
  ///   for the same request (`width=100pt`: 139 px here vs 138 in the engine).
  ///   It also silently ignored every unit that was not `pt`/`px`.
  /// * **Rotation is the true bounding box**, not a 90/270 axis swap. That
  ///   matches what `convert -rotate` actually writes to disk for an oblique
  ///   angle. It is ordered relative to scaling by key order, as Perl and
  ///   graphicx do — see `parse_graphicx_options`. Witness for the rotation
  ///   mattering at all: 1303.5091 Figs 5-7, `[angle=90,scale=0.75]`, which
  ///   rendered upside-down before any of it — still correct here: a uniform
  ///   scale commutes with a rotation, so its order does not change the box.
  ///
  /// Witness for the width-only path: astro-ph0005397 Fig 11 (sfh_burst), where
  /// feeding the unscaled raw height back through displayed square sources as
  /// 4:1 ribbons.
  fn apply_graphicx_transforms(raw_w: u32, raw_h: u32, options: &str, dpi: u32) -> (u32, u32) {
    let ops = latexml_core::util::image::parse_graphicx_options(options);
    let (w, h) = (f64::from(raw_w), f64::from(raw_h));
    Self::apply_graphicx_op_list(w, h, (72.0, 72.0), &ops, dpi)
  }

  /// [`Self::apply_graphicx_transforms`] over an already-parsed op list, for pixels at `ppi` per inch: shown at `dpi`,
  /// the box pdfTeX sets (the pixels at their own density, OD #1188) is `dpi` px per inch, and so is an option's bp
  /// (`dpi / 72`; Perl's `DPI/72.27`, Util/Image.pm:223, takes the bp for a pt, KNOWN_PERL_ERRORS #1142).
  fn apply_graphicx_op_list(
    raw_w: f64,
    raw_h: f64,
    ppi: (f64, f64),
    ops: &[GraphicxOp],
    dpi: u32,
  ) -> (u32, u32) {
    let dpi = dpi as f64;
    // A negative factor is sized by its magnitude; the reflection is not drawn (row GRAPHICXNEGREFLECT). Perl's
    // `ceil($w * $a1)` (Util/Image.pm:230) keeps the sign: a 1 px image.
    // (`scale=1` is no step to round up at: Perl's `ceil` leaves its whole pixels, a PDF's 213.33 px stay 213)
    let ops: Vec<GraphicxOp> = ops
      .iter()
      .filter(|op| !matches!(op, GraphicxOp::Scale { x, y } if (*x, *y) == (1.0, 1.0)))
      .map(|op| match *op {
        GraphicxOp::Scale { x, y } => GraphicxOp::Scale { x: x.abs(), y: y.abs() },
        ref other => other.clone(),
      })
      .collect();
    let (w, h) = latexml_core::util::image::apply_graphicx_ops(
      raw_w * dpi / ppi.0,
      raw_h * dpi / ppi.1,
      &ops,
      dpi / 72.0,
      true,
    );
    // The nearest pixel; an image attribute of 0 is useless to a browser, so at least one.
    (w.round().max(1.0) as u32, h.round().max(1.0) as u32)
  }

  /// Content fingerprint for graphics-asset deduplication: the SHA-256 of the
  /// file's bytes ([`crate::graphics_cache::SourceDigest`], whose state also
  /// keys the conversion cache, so a converted source is read once). Returns
  /// `None` if the file can't be opened.
  ///
  /// Purpose: byte-identical files `x1.pdf` and `x2.pdf` (e.g. shared
  /// figures across subsections, or duplicated by the author) should
  /// share one rasterized PNG/SVG in the output bundle. Both `<img>`
  /// tags then reference the first-seen filename's stem — saves both
  /// conversion time AND output-bundle disk space.
  fn digest_file_content(path: &str) -> Option<crate::graphics_cache::SourceDigest> {
    crate::graphics_cache::SourceDigest::of_file(Path::new(path))
  }

  /// The graphicx ops that change the pixels of `source`, in order: a
  /// `bb`/`trim`/`viewport` window and an `angle=` turn — Perl's non-trivial ops
  /// (`image_graphicx_is_trivial`, `Util/Image.pm` L282-284), less `page`,
  /// which only picks the source page, and `reflect`, which Rust never applied.
  fn physical_ops(options: &str, source: &str) -> Vec<GraphicxOp> {
    latexml_core::util::image::graphicx_ops_for(options, Path::new(source))
      .into_iter()
      .filter(|op| match op {
        // `trim=0 0 0 0` (common with `clip`) crops nothing; a negative amount adds a margin, as in TeX.
        GraphicxOp::Trim { l, b, r, t } => [l, b, r, t].iter().any(|v| **v != 0.0),
        GraphicxOp::Clip { .. } => true,
        GraphicxOp::Rotate(angle) => angle.abs() > 0.5,
        _ => false,
      })
      .collect()
  }

  /// Crop a vector render of a PDF page to a `trim`/`viewport` box: the
  /// vector counterpart of [`Self::transform_raster_inplace`]'s `-crop`. The
  /// render's root `viewBox` spans the page in bp (`mutool`, `pdftocairo`), so
  /// the box narrows the `viewBox`, and `width`/`height` shrink with it in
  /// their own units. A box past the page keeps its size, as in TeX.
  /// `Ok(None)` when the box keeps the whole page; `Err` when the root lacks a
  /// usable `viewBox`, `width` or `height`, and the caller renders a raster to
  /// crop instead. Witness 2605.06510 (`trim=0cm 0.25cm 0cm 0.1cm,clip` on PDF legends).
  fn crop_svg(text: &str, op: &GraphicxOp) -> Result<Option<String>, String> {
    use latexml_core::util::image::{svg_attr_value, svg_number as number, svg_root_tag};
    let tag = svg_root_tag(text).ok_or("no <svg> root")?;
    let view: Vec<f64> = svg_attr_value(tag, "viewBox")
      .ok_or("no viewBox")?
      .split(|c: char| c.is_whitespace() || c == ',')
      .filter(|v| !v.is_empty())
      .filter_map(|v| v.parse().ok())
      .collect();
    let [vx, vy, vw, vh] = view[..] else {
      return Err("unreadable viewBox".to_string());
    };
    // The kept box, from the page's top-left corner, in bp.
    let (x0, y0, x1, y1) = match *op {
      GraphicxOp::Trim { l, b, r, t } => (l, t, vw - r, vh - b),
      GraphicxOp::Clip { l, b, r, t } => (l, vh - t, r, vh - b),
      _ => return Ok(None),
    };
    if x1 - x0 <= 0.0 || y1 - y0 <= 0.0 || x0 >= vw || y0 >= vh || x1 <= 0.0 || y1 <= 0.0 {
      return Err("the box keeps nothing".to_string());
    }
    if [x0, y0, x1 - vw, y1 - vh].iter().all(|v| v.abs() < 1e-6) {
      return Ok(None);
    }
    // `width`/`height` scaled in their own unit (`432` or `432pt`).
    let scaled = |name: &str, ratio: f64| -> Option<String> {
      let raw = svg_attr_value(tag, name)?.trim();
      let split = raw
        .find(|c: char| c.is_ascii_alphabetic() || c == '%')
        .unwrap_or(raw.len());
      let (num, unit) = raw.split_at(split);
      if unit == "%" {
        return None;
      }
      Some(format!(
        "{}{unit}",
        number(num.parse::<f64>().ok()? * ratio)
      ))
    };
    let width = scaled("width", (x1 - x0) / vw).ok_or("no usable width")?;
    let height = scaled("height", (y1 - y0) / vh).ok_or("no usable height")?;
    let view_box = [vx + x0, vy + y0, x1 - x0, y1 - y0].map(number).join(" ");
    Self::with_svg_root_attrs(text, &[
      ("viewBox", view_box),
      ("width", width),
      ("height", height),
    ])
    .map(Some)
  }

  /// An author's SVG with its drawing, `w` x `h` px, cut to a window or turned by `op`: its root put inside another, of the
  /// new box, so what units the author draws in does not matter. With the size of that box; `None` where nothing is cut.
  fn frame_svg(text: &str, (w, h): (u32, u32), op: &GraphicxOp) -> Option<(String, (u32, u32))> {
    use latexml_core::util::image::{apply_graphicx_ops, crop_window, svg_number, svg_root_tag};
    // (a root's `x` and `y` place it only once it is nested)
    let place =
      [("x", 0), ("y", 0), ("width", w), ("height", h)].map(|(name, px)| (name, px.to_string()));
    let text = Self::with_svg_root_attrs(text, &place).ok()?;
    let root = svg_root_tag(&text)?.as_ptr() as usize - text.as_ptr() as usize;
    let (w, h) = (f64::from(w), f64::from(h));
    let (width, height, place) = if let GraphicxOp::Rotate(angle) = op {
      let (width, height) = apply_graphicx_ops(w, h, std::slice::from_ref(op), 1.0, false);
      let [x, y, angle, dx, dy] =
        [width / 2.0, height / 2.0, -angle, -w / 2.0, -h / 2.0].map(svg_number);
      let place = format!("translate({x} {y}) rotate({angle}) translate({dx} {dy})");
      (width, height, place)
    } else {
      let px = SVG_PPI.0 / 72.0;
      let [l, b, r, t] = crop_window(op, w / px, h / px)?.map(|corner| corner * px);
      let [dx, dy] = [-l, t - h].map(svg_number);
      (r - l, t - b, format!("translate({dx} {dy})"))
    };
    let [wide, high] = [width, height].map(svg_number);
    let framed = format!(
      r#"{}<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{high}" viewBox="0 0 {wide} {high}"><g transform="{place}">{}</g></svg>"#,
      &text[..root],
      &text[root..]
    );
    Some((framed, (width.round() as u32, height.round() as u32)))
  }

  /// Size a vector render's root to its display size in pixels, as Perl scales its raster to it (`Util/Image.pm`
  /// L382-389): `width`/`height` set, the `viewBox` kept (made from the old size when the root has none). A drawing
  /// graphicx scales x and y apart (`stretch`) fills the box (`preserveAspectRatio="none"`); any other keeps its ratio.
  fn size_svg(text: &str, width: u32, height: u32, stretch: bool) -> Result<String, String> {
    use latexml_core::util::image::{svg_attr_value, svg_implied_view_box, svg_root_tag};
    let tag = svg_root_tag(text).ok_or("no <svg> root")?;
    let mut attrs = vec![("width", width.to_string()), ("height", height.to_string())];
    if stretch {
      attrs.push(("preserveAspectRatio", "none".to_string()));
    }
    if svg_attr_value(tag, "viewBox").is_none() {
      let view_box = svg_implied_view_box(tag).ok_or("no viewBox and no usable size")?;
      attrs.push(("viewBox", view_box));
    }
    Self::with_svg_root_attrs(text, &attrs)
  }

  /// `text` with its root `<svg>` start tag given `attrs`: each value replaced, or appended when absent.
  fn with_svg_root_attrs(text: &str, attrs: &[(&str, String)]) -> Result<String, String> {
    latexml_core::util::image::with_svg_root_attrs(text.as_bytes(), attrs)
      .and_then(|bytes| String::from_utf8(bytes).ok())
      .ok_or_else(|| "no <svg> root".to_string())
  }

  /// Crop and turn the raster at `dest` in one `convert` run, as Perl's
  /// `image_graphicx_complex` does with `Crop` then `Rotate` (`Util/Image.pm`
  /// L390-418; witness 2510.17772): the crop first, whatever the key order,
  /// and the graphicx angle
  /// (counter-clockwise) negated for `-rotate` (clockwise). `px_per_bp` is the
  /// raster's own pixels per bp. Returns the cropped size before the turn —
  /// the size the remaining (scaling and turning) ops then apply to — or
  /// `None` when nothing was cropped.
  ///
  /// The result replaces `dest` by rename, never by writing through it: a `dest`
  /// an older binary wrote may be a hard link to a graphics-cache entry.
  fn transform_raster_inplace(
    dest: &str,
    ops: &[GraphicxOp],
    px_per_bp: f64,
  ) -> Result<Option<(u32, u32)>, String> {
    take_converter_diag(); // this run's diagnostic only
    let (w, h) = Self::read_image_dimensions(dest)
      .ok_or_else(|| format!("couldn't read the size of {dest}"))?;
    let crop = ops
      .iter()
      .find_map(|op| latexml_core::util::image::graphicx_crop_rect(w, h, op, px_per_bp));
    let angle: f64 = ops
      .iter()
      .map(|op| {
        if let GraphicxOp::Rotate(a) = op {
          *a
        } else {
          0.0
        }
      })
      .sum();
    if crop.is_none() && angle.abs() <= 0.5 {
      return Ok(None);
    }
    // `convert` picks the output format from the extension, which the staged name keeps last.
    let staged = crate::writer::Staged::beside(Path::new(dest));
    let tmp = staged.path();
    let mut cmd = std::process::Command::new(im_convert_program());
    cmd.arg(dest);
    if let Some((x, y, cw, ch)) = crop {
      let past = x < 0
        || y < 0
        || i64::from(x) + i64::from(cw) > i64::from(w)
        || i64::from(y) + i64::from(ch) > i64::from(h);
      // `+repage` first as well: a PNG `oFFs` or GIF page offset would
      // otherwise place the crop on the virtual canvas.
      cmd.arg("+repage");
      if past {
        // `-extent` adds what lies past the image: clear, or white where the format has no clear pixel.
        let opaque = ["jpg", "jpeg"].contains(&ext_from_path(dest));
        cmd.args([
          "-background",
          if opaque { "white" } else { "none" },
          "-extent",
        ]);
      } else {
        cmd.arg("-crop");
      }
      cmd.arg(format!("{cw}x{ch}{x:+}{y:+}")).arg("+repage");
    }
    if angle.abs() > 0.5 {
      cmd.arg("-rotate").arg(format!("{}", -angle));
    }
    cmd.arg(tmp);
    let timeout = std::time::Duration::from_secs(Self::convert_timeout_secs());
    let ran = Self::run_with_timeout(cmd, timeout)
      .map(|status| status.success())
      .unwrap_or(false);
    if !ran || !tmp.exists() || staged.install(Path::new(dest)).is_err() {
      let why = take_converter_diag().unwrap_or_else(|| "no converter diagnostic".to_string());
      return Err(format!(
        "`{}` could not crop or turn {dest}: {why}",
        im_convert_program()
      ));
    }
    Ok(crop.map(|(_, _, cw, ch)| (cw, ch)))
  }

  /// The directories a page's images are placed by: the search paths, the source directory, the destination's and
  /// the site directory (Perl `Post.pm` L698-706: the destination's unless `--sitedirectory`).
  fn page_dirs(&self, doc: &PostDocument) -> PageDirs {
    let mut search_paths = self.find_graphics_paths(doc);
    search_paths.extend(doc.get_search_paths().iter().cloned());
    // Also add source directory
    let source_dir = doc.get_source_directory().to_string();
    if !source_dir.is_empty() && !search_paths.contains(&source_dir) {
      search_paths.push(source_dir.clone());
    }
    // Add current directory as fallback (never for a confined conversion, unless it is one of the roots)
    if !search_paths.iter().any(|p| p == ".") && latexml_core::util::pathname::cwd_allowed() {
      search_paths.push(".".to_string());
    }
    let dest_dir = doc.get_destination_directory().unwrap_or(".").to_string();
    let site_dir = doc.get_site_directory().unwrap_or(&dest_dir).to_string();
    PageDirs {
      search_paths,
      source_dir,
      dest_dir,
      site_dir,
      cache_dir: doc.get_destination_directory().map(String::from),
    }
  }

  /// Name the images of one page before any page is rendered, writing nothing; [`Self::commit_names`] then stores the
  /// names of every planned page, in page order. The serial and the parallel render (`render_workers.rs`) both look
  /// them up, so a page's names never depend on which process renders it, nor on CrossRef's copies of other pages'
  /// titles into its navigation, which meet an image before its own page does (issue 995). Whether the page has
  /// images to name.
  pub fn plan_names(&mut self, doc: &PostDocument) -> bool {
    let nodes = self.to_process(doc);
    if nodes.is_empty() {
      return false;
    }
    let dirs = self.page_dirs(doc);
    let mut names = std::mem::take(&mut self.names);
    let requests = self
      .describe(doc, &nodes, &dirs, &mut names, self.effective_dpi(doc))
      .iter()
      .filter_map(|desc| desc.request().cloned())
      .collect();
    let cache = names.cache.clone().unwrap_or_else(|| doc.cache().clone());
    names.pending.push(PendingPage { cache, dirs, requests });
    names.planning = true;
    self.names = names;
    true
  }

  /// Whether a page's names were planned ([`Self::plan_names`]).
  pub fn planned(&self) -> bool { self.names.planning }

  /// Store the planned pages' names: one transaction per destination directory, so runs writing into one folder at
  /// once never hand out one name twice.
  pub fn commit_names(&mut self) {
    let names = &mut self.names;
    names.planning = true;
    let pending = std::mem::take(&mut names.pending);
    let prefix = names.prefix.clone().unwrap_or_else(|| "x".to_string());
    let mut done: Vec<String> = Vec::new();
    for first in &pending {
      let dir = &first.dirs.dest_dir;
      if done.contains(dir) {
        continue;
      }
      done.push(dir.clone());
      let pages: Vec<Vec<Request>> = pending
        .iter()
        .filter(|p| p.dirs.dest_dir == *dir)
        .map(|p| p.requests.clone())
        .collect();
      let resolved = Self::resolve_names(
        &first.cache,
        &first.dirs,
        &prefix,
        &pages,
        self.cache_policy,
      );
      for (requests, resolved) in pages.iter().zip(resolved) {
        for (request, resolved) in requests.iter().zip(resolved) {
          names
            .planned
            .insert((dir.clone(), request.key.clone()), resolved.name);
        }
      }
    }
  }

  /// The planned names, as (destination directory, key, destination, vector render), for the render workers.
  pub fn planned_names(&self) -> Vec<(String, String, String, Option<String>)> {
    let mut list: Vec<_> = self
      .names
      .planned
      .iter()
      .map(|((dir, key), name)| {
        (
          dir.clone(),
          key.clone(),
          name.dest.clone(),
          name.alt.clone(),
        )
      })
      .collect();
    list.sort();
    list
  }

  /// A render worker's Graphics: the parent's planned names ([`Self::planned_names`]).
  #[must_use]
  pub fn with_planned_names(mut self, list: Vec<(String, String, String, Option<String>)>) -> Self {
    self.names.planning = true;
    self.names.planned = list
      .into_iter()
      .map(|(dir, key, dest, alt)| ((dir, key), ResourceName { dest, alt }))
      .collect();
    self
  }

  /// Name images in `cache`, the run's (every page's [`PostDocument::cache`] is the run's too, unless a page was made
  /// apart from the run's options).
  #[must_use]
  pub fn with_doc_cache(mut self, cache: DocCache) -> Self {
    self.names.cache = Some(cache);
    self
  }

  /// What each node needs: its source, and the request that names its image (Perl `transformGraphic`'s key,
  /// `Post/Graphics.pm` L240-245, with the source's content digest). `dpi` is the page's ([`Self::effective_dpi`]).
  fn describe(
    &self,
    doc: &PostDocument,
    nodes: &[Node],
    dirs: &PageDirs,
    names: &mut ResourceNames,
    dpi: u32,
  ) -> Vec<NodeDesc> {
    let PageDirs {
      source_dir, dest_dir, site_dir, ..
    } = dirs;
    let mut descs = Vec::with_capacity(nodes.len());
    let cache = names.cache.clone().unwrap_or_else(|| doc.cache().clone());
    let ours = |path: &str| Self::our_output(&cache, dirs, path);
    for node in nodes {
      let options = node.get_attribute("options").unwrap_or_default();
      let mut files = self.find_graphic_files(node, dirs, &ours).into_iter();
      let Some(source) = files.next() else {
        let graphic = node
          .get_attribute("graphic")
          .unwrap_or_else(|| "none".to_string());
        descs.push(NodeDesc::NotFound(graphic));
        continue;
      };
      let src_ext = Path::new(&source)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
      // A single-page format has no page to select, as pdfTeX ignores `page=` on a PNG: copied as it is (#791, OD #1026).
      const SINGLE_PAGE: &[&str] = &["svg", "png", "jpg", "jpeg"];
      let page =
        Self::parse_page_option(&options).filter(|_| !SINGLE_PAGE.contains(&src_ext.as_str()));
      let props = self.type_properties.get(&src_ext).cloned();
      // Robustness guard (surpass-Perl; user directive 2026-06-22). A source
      // type with no explicit `destination_type` defaults to a WEB-NATIVE
      // target: keep web-native sources (svg/png/gif/jpg/jpeg) as-is, but
      // rasterize anything else to `png`. This guarantees a non-web-native
      // source is ALWAYS routed through Plan::Convert and never Plan::Copy'd
      // verbatim — closing the hole for the unmapped `.postscript` graphics
      // type (and any future addition) where a raw .ps/.eps/.pdf/.ai could
      // otherwise reach the web. Perl defaults dest_type to srctype here
      // (Graphics.pm:244, `$type = $properties{destination_type} || $srctype`),
      // which would copy such a source raw; we deliberately diverge so the web
      // output is never a raw .eps/.ps/.pdf the browser can't render.
      const WEB_NATIVE: &[&str] = &["svg", "png", "gif", "jpg", "jpeg"];
      let dest_type = props
        .as_ref()
        .and_then(|p| p.destination_type.as_ref())
        .cloned()
        .unwrap_or_else(|| {
          if WEB_NATIVE.contains(&src_ext.as_str()) {
            src_ext.clone()
          } else {
            "png".to_string()
          }
        });
      let needs_conversion = dest_type != src_ext;
      let has_page = page.is_some();
      // A raster whose pixels are cropped (`trim`/`viewport`) or turned
      // (`angle=`) gets a file of its own, as Perl gives a complex transform a
      // new resource name (`Post/Graphics.pm` L318-323): transforming the plain
      // copy in place changed every other use of the same source (2510.17772: ten
      // `trim=…,clip` figures). A non-raster source keeps Perl's refusal
      // (warned in `Plan::Copy` below).
      let raster = props.as_ref().and_then(|p| p.raster).unwrap_or(true);
      // Perl's `raster` is "may be transformed as pixels" (`Post/Graphics.pm` L266), true for a PDF; its pixels are
      // drawn at the render density when it is a PDF or PostScript, else when its type's size is in points (`unit`,
      // L40).
      let drawn = Self::is_drawn(&source, props.as_ref().is_some_and(|p| p.unit == "point"));
      let ops = if needs_conversion || raster {
        Self::physical_ops(&options, &source)
      } else {
        Vec::new()
      };
      let transform = !ops.is_empty();
      // What the file's bytes depend on besides the source, its page and type: the crop and the turn. A scale or a
      // size (`width=0.5\textwidth`) sizes the `<img>` only, so two widths share one file, and a width edited keeps it,
      // unless it sizes a vector render's root (`sized` below).
      let made = if transform {
        format!("{ops:?}")
      } else {
        String::new()
      };
      // Perl's key (`ref($self):reldir/name.srctype.type|transform`) and the content the destination holds: one
      // file per content, a changed image a new key. Unreadable, a source is known by its path.
      let rel = latexml_core::util::pathname::relative(&source, source_dir);
      // The source as the names it owns record it: relative to the destination, so a moved folder keeps them.
      let owned_source = {
        use latexml_core::util::pathname::{absolute, relative};
        relative(&absolute(&source), &absolute(dest_dir))
      };
      let digest = names.digest(&source);
      let identity = digest.as_ref().map_or_else(
        || format!("path:{source}"),
        |d| d.content().iter().map(|b| format!("{b:02x}")).collect(),
      );
      let key = format!("LaTeXML::Post::Graphics:{rel}.{dest_type}|{options}|{identity}");
      if needs_conversion || has_page || transform {
        // A vector render is cropped through its `viewBox` (`crop_svg`); only a turn needs the raster. The
        // vector-SVG path is tried for small PDFs only (`should_try_svg_path`), into `<name>.svg` beside the raster.
        let turned = ops.iter().any(|op| matches!(op, GraphicxOp::Rotate(_)));
        let vector = !turned && Self::should_try_svg_path(&source, self.svg_threshold_kb);
        // A vector render is shown at its own size where a stylesheet sizes the object `auto` (ar5iv.css): sized, its
        // root is the display size, as Perl's raster is (`Util/Image.pm` L382-389), so each size is a file of its own
        // (Perl's key holds the transform, `Post/Graphics.pm` L244-245). Witnesses 1605.07806, 2403.09205, 1104.5392,
        // 1509.02249, 1601.05000. A non-positive factor (`scale=-1` turns the figure at full size, `width=-100pt`
        // reflects it at 100pt) keeps the render's own size, as the object's 1x1 would hide it.
        let mut sizing: Vec<GraphicxOp> = if vector {
          latexml_core::util::image::parse_graphicx_options(&options)
            .into_iter()
            .filter(|op| matches!(op, GraphicxOp::Scale { .. } | GraphicxOp::ScaleTo { .. }))
            .collect()
        } else {
          Vec::new()
        };
        if sizing.iter().any(|op| match *op {
          GraphicxOp::Scale { x, y } => x <= 0.0 || y <= 0.0,
          GraphicxOp::ScaleTo { w, h, .. } => {
            w.is_some_and(|w| w <= 0.0) || h.is_some_and(|h| h <= 0.0)
          },
          _ => false,
        }) {
          sizing.clear();
        }
        let sized = if sizing.is_empty() {
          String::new()
        } else {
          format!("|{sizing:?}@{dpi}")
        };
        // The first conversion of a source keeps its stem, for readable URLs (`figures/mock1/plot.pdf` →
        // `plot.png`; witness 2606.30620, arXiv/html_feedback#6922: Figures 2/4/5 all used
        // `figures/{mock1,mock3,jackpot}/chi2_residuals.pdf`), a sized one too (its other sizes take `xN`), unless the
        // stem lands beside its source, where a run without the cache reads it back as the figure; a page or a
        // transform is a generated name, as Perl's every conversion is (`Post/Graphics.pm` L318-319).
        let stem = Path::new(&source)
          .file_stem()
          .and_then(|s| s.to_str())
          .unwrap_or("image")
          .to_string();
        let page_key = page.map_or(String::new(), |p| p.to_string());
        // Two files of the same bytes are one image, unless another file may stand in for either.
        let others: Vec<String> = files.collect();
        let stand_ins = if others.is_empty() {
          String::new()
        } else {
          format!("|{}", others.join("|"))
        };
        let request = Request {
          key,
          bytes: format!("{dest_type}|{identity}|{page_key}|{made}{sized}{stand_ins}"),
          owner: format!("{dest_type}|{page_key}|{made}{sized}|{owned_source}"),
          source: owned_source,
          identity,
          proposal: if has_page
            || transform
            || (!sizing.is_empty() && Self::beside(&source, dest_dir))
          {
            Proposal::Generated
          } else {
            Proposal::Stem(stem)
          },
          ext: dest_type,
          svg_alt: vector || others.iter().any(|file| ext_from_path(file) == "svg"),
          copy: false,
          output: if transform || !sizing.is_empty() {
            Output::Made
          } else {
            Output::Render(page)
          },
        };
        descs.push(NodeDesc::Convert(Box::new(ConvertDesc {
          source,
          others,
          options,
          digest,
          page,
          needs_conversion,
          ops,
          drawn,
          vector,
          sizing,
          request,
        })));
      } else {
        let ext = Path::new(&source)
          .extension()
          .map(|ext| ext.to_string_lossy().into_owned())
          .unwrap_or_default();
        // An SVG without a `viewBox` is copied with one (`copy_file`), so in place its copy is another file.
        let changed = Self::implied_view_box(&source);
        let target = Self::copy_target(dest_dir, &rel);
        let in_place = crate::writer::same_file(Path::new(&source), Path::new(&target));
        let request = Request {
          key,
          bytes: changed.as_ref().map_or_else(
            || format!("copy|{identity}"),
            |view_box| format!("copy|viewBox {view_box}|{identity}"),
          ),
          owner: format!("copy|{owned_source}"),
          source: owned_source,
          identity,
          proposal: Self::kept_path(&rel, dest_dir, site_dir)
            .filter(|_| changed.is_none() || !in_place)
            .map_or(Proposal::Generated, Proposal::Kept),
          ext,
          svg_alt: false,
          copy: true,
          output: Output::Source,
        };
        descs.push(NodeDesc::Copy {
          source,
          options,
          request: Box::new(request),
        });
      }
    }
    descs
  }

  /// The names of a page's requests: the planned ones, else named now (a gap when the run planned, warned: the name
  /// then depends on the page render order).
  fn names_for(
    doc: &PostDocument,
    descs: &[NodeDesc],
    dirs: &PageDirs,
    names: &mut ResourceNames,
    policy: crate::graphics_cache::CachePolicy,
  ) -> Vec<Option<ResourceName>> {
    let mut out: Vec<Option<ResourceName>> = descs
      .iter()
      .map(|desc| {
        let request = desc.request()?;
        names
          .planned
          .get(&(dirs.dest_dir.clone(), request.key.clone()))
          .cloned()
      })
      .collect();
    let misses: Vec<usize> = (0..descs.len())
      .filter(|&i| out[i].is_none() && descs[i].request().is_some())
      .collect();
    if misses.is_empty() {
      return out;
    }
    let requests: Vec<Request> = misses
      .iter()
      .filter_map(|&i| descs[i].request().cloned())
      .collect();
    let planning = names.planning;
    let prefix = names.prefix.clone().unwrap_or_else(|| "x".to_string());
    let cache = names.cache.clone().unwrap_or_else(|| doc.cache().clone());
    let resolved = Self::resolve_names(&cache, dirs, &prefix, &[requests], policy)
      .into_iter()
      .next()
      .unwrap_or_default();
    for (&i, resolved) in misses.iter().zip(resolved) {
      if planning && resolved.allocated {
        Warn!(
          "unexpected",
          "resource_name",
          "Graphics: {} was not named before the pages were rendered; {} depends on the render order",
          descs[i].request().map_or("", |r| r.key.as_str()),
          resolved.name.dest
        );
      }
      out[i] = Some(resolved.name);
    }
    out
  }

  /// Phase 1 of [`Processor::process`]: each node's image, named by the resource cache, and the conversions to run.
  /// It writes nothing.
  fn plan_page(
    &self,
    doc: &PostDocument,
    nodes: &[Node],
    dirs: &PageDirs,
    names: &mut ResourceNames,
    dpi: u32,
  ) -> PagePlan {
    let descs = self.describe(doc, nodes, dirs, names, dpi);
    let resolved = Self::names_for(doc, &descs, dirs, names, self.cache_policy);
    let dest_dir = &dirs.dest_dir;
    let mut plans: Vec<Plan> = Vec::with_capacity(nodes.len());
    let mut convert_jobs: Vec<ConvertJob> = Vec::new();
    // A job id per conversion this page runs or reuses; the page's own repeats share one.
    let mut next_job_id = 0usize;
    let mut convert_job_ids: HashMap<String, usize> = HashMap::default();
    // Outcomes an earlier page's conversion already produced (`ResourceNames::converted`).
    let mut known: Vec<ConvertOutcome> = Vec::new();
    for (idx, (desc, name)) in descs.into_iter().zip(resolved).enumerate() {
      let name = name.unwrap_or_else(|| ResourceName {
        dest: String::new(),
        alt:  None,
      });
      match desc {
        NodeDesc::NotFound(graphic) => plans.push(Plan::NotFound { idx, graphic }),
        NodeDesc::Copy { source, options, .. } => {
          // One copy per destination file: a byte-identical source points at the same one.
          let memo = (dest_dir.clone(), name.dest.clone());
          let (rel, copy) = match names.copies.get(&memo) {
            Some(rel) => (rel.clone(), false),
            None => {
              names.copies.insert(memo, name.dest.clone());
              (name.dest, true)
            },
          };
          plans.push(Plan::Copy {
            idx,
            source,
            options,
            rel,
            copy,
          });
        },
        NodeDesc::Convert(desc) => {
          let ConvertDesc {
            source,
            others,
            options,
            digest,
            page,
            needs_conversion,
            ops,
            drawn,
            vector,
            sizing,
            ..
          } = *desc;
          let memo = (dest_dir.clone(), name.dest.clone());
          let job_id = if let Some(&job_id) = convert_job_ids.get(&name.dest) {
            job_id
          } else {
            let job_id = next_job_id;
            next_job_id += 1;
            convert_job_ids.insert(name.dest.clone(), job_id);
            match names.converted.get(&memo) {
              // An earlier page made this image: it again (Perl's `cacheLookup`).
              Some((_, Some(outcome))) => known.push(ConvertOutcome { job_id, ..outcome.clone() }),
              // An earlier page's conversion failed: tried again, into the same file.
              Some((job, None)) => convert_jobs.push(ConvertJob { job_id, ..job.clone() }),
              None => {
                let abs = |rel: &str| {
                  PathBuf::from(dest_dir)
                    .join(rel)
                    .to_string_lossy()
                    .to_string()
                };
                let svg_paths = name
                  .alt
                  .as_ref()
                  .map(|rel_svg| (rel_svg.clone(), abs(rel_svg)));
                // A drawn source is cropped at the density it is rendered at (2011.13011 fig3.pdf, 26 dpi, was cropped
                // at 72); a raster in its own pixels (a TIFF converted to PNG keeps them: `-density` does not resample).
                let density = Self::raster_density_for_source(&source, page);
                let ppi = if drawn {
                  (density as f64, density as f64)
                } else {
                  Self::raster_ppi(&source)
                };
                let window = if needs_conversion && page.is_none() {
                  Self::postscript_window(&source, &ops)
                } else {
                  None
                };
                let stand_ins = others
                  .into_iter()
                  .map(|source| StandIn {
                    ops: Self::physical_ops(&options, &source),
                    ppi: Self::source_ppi(&source, Self::raster_density_for_source(&source, page)),
                    source,
                  })
                  .collect();
                let job = ConvertJob {
                  job_id,
                  stand_ins,
                  window,
                  copy_source: !needs_conversion && page.is_none(),
                  source,
                  digest,
                  page,
                  abs_dest_str: abs(&name.dest),
                  rel_dest: name.dest.clone(),
                  svg_paths,
                  vector,
                  ops,
                  density,
                  ppi,
                  sizing,
                  dpi,
                };
                names.converted.insert(memo, (job.clone(), None));
                convert_jobs.push(job);
              },
            }
            job_id
          };
          plans.push(Plan::Convert { idx, options, job_id });
        },
      }
    }
    PagePlan {
      plans,
      jobs: convert_jobs,
      known,
    }
  }

  /// Name `pages` in `cache`'s store of the destination directory, in one transaction ([`crate::resource_cache`]).
  fn resolve_names(
    cache: &DocCache,
    dirs: &PageDirs,
    prefix: &str,
    pages: &[Vec<Request>],
    policy: crate::graphics_cache::CachePolicy,
  ) -> Vec<Vec<crate::resource_cache::Resolved>> {
    let cache_file = Path::new(&dirs.dest_dir)
      .join(crate::document::CACHE_FILE)
      .display()
      .to_string();
    let usable =
      |name: &ResourceName| Self::kept_path(&name.dest, &dirs.dest_dir, &dirs.site_dir).is_some();
    // Emitted once the transaction is done: one that fails runs again in memory and meets the same entries.
    let warnings = std::cell::RefCell::new(Vec::<String>::new());
    let warn = |w: String| {
      let mut warnings = warnings.borrow_mut();
      if !warnings.contains(&w) {
        warnings.push(w);
      }
    };
    // Each file read once per call: a store in memory asks of every `xN` in the folder for every image.
    let digests = Digests::default();
    let vouch = |r: &Request, name: &ResourceName, source: &str| {
      Self::vouch(r, name, source, dirs, &cache_file, &warn, &digests)
    };
    // The file a name writes is at its lexical path, as a copy is written (`copy_target`).
    let file = |part: &str| PathBuf::from(Self::copy_target(&dirs.dest_dir, part));
    let present = |part: &str| std::fs::symlink_metadata(file(part)).is_ok();
    // A store on its file knows the files it named: any other in the folder is not `r`'s (a document's whose cache was
    // deleted; an author's, converting in place), but a copy's kept path that is its source (in place).
    let not_owned = |r: &Request, name: &ResourceName| {
      std::iter::once(&name.dest).chain(&name.alt).any(|part| {
        present(part) && !(r.copy && part == &name.dest && Self::is_source(r, part, dirs))
      })
    };
    // A store in memory in place of its file does not: a file of the name holding what `r` writes is the one an
    // earlier run wrote for it, which a rerun takes again.
    let holds_other = |r: &Request, name: &ResourceName| {
      std::iter::once(&name.dest).chain(&name.alt).any(|part| {
        present(part)
          && !Self::holds_output(r, &file(part), part == &name.dest, dirs, policy, &digests)
      })
    };
    let names = cache.with_store(dirs.cache_dir.as_deref(), |store| {
      let on_file = store.wants_file();
      // Whether the store runs in memory is known only inside the transaction: a file that fails in it is
      // replaced by memory, and the names are planned again there.
      store.immediate(|tx, fell_back| {
        warnings.borrow_mut().clear();
        let on_disk: Option<crate::resource_cache::OnDisk> = if fell_back {
          Some(&holds_other)
        } else if on_file {
          Some(&not_owned)
        } else {
          None
        };
        let checks = crate::resource_cache::Checks {
          prefix,
          usable: &usable,
          vouch: &vouch,
          on_disk,
          cache: &cache_file,
          warn: &warn,
        };
        crate::resource_cache::resolve(tx, &checks, pages)
      })
    });
    for w in warnings.into_inner() {
      Warn!("unexpected", "cache", "{}", w);
    }
    // A transaction that failed in memory too (reported, an Error) names nothing: each page asks again as it renders.
    names.unwrap_or_default()
  }

  /// Whether the file at `path` is one an earlier run wrote into the destination directory, by its cache
  /// (`document::is_own_output`).
  fn our_output(cache: &DocCache, dirs: &PageDirs, path: &str) -> bool {
    use latexml_core::util::pathname::{absolute, relative};
    let rel = relative(&absolute(path), &absolute(&dirs.dest_dir));
    let entry = |key: &str| cache.lookup(dirs.cache_dir.as_deref(), &format!("_{key}_{rel}"));
    crate::document::is_own_output(&rel, entry("owner").as_deref(), entry("source").as_deref())
  }

  /// Whether `source` lies in `dir` itself (converting in place), so a file named after it there is its sibling.
  fn beside(source: &str, dir: &str) -> bool {
    let source = latexml_core::util::pathname::absolute(source);
    Path::new(&source)
      .parent()
      .is_some_and(|parent| latexml_core::util::pathname::same_file(parent, dir))
  }

  /// Whether `part` in the destination directory is `r`'s source itself (a copy's kept path, converting in place).
  fn is_source(r: &Request, part: &str, dirs: &PageDirs) -> bool {
    let (target, source) = (
      Self::copy_target(&dirs.dest_dir, part),
      Self::copy_target(&dirs.dest_dir, &r.source),
    );
    target == source || latexml_core::util::pathname::same_file(&target, &source)
  }

  /// Whether the file at `path` holds what `r` writes there: a copy its source's bytes; a render (`raster`, else the
  /// vector `.svg` beside it) the graphics cache's entry for its source. A cropped or turned image is never known.
  fn holds_output(
    r: &Request,
    path: &Path,
    raster: bool,
    dirs: &PageDirs,
    policy: crate::graphics_cache::CachePolicy,
    digests: &Digests,
  ) -> bool {
    use latexml_core::util::pathname::absolute;
    let Some(held) = digests.content(path) else {
      return false;
    };
    let source = absolute(&Path::new(&dirs.dest_dir).join(&r.source).to_string_lossy());
    match r.output {
      Output::Source => match Self::with_view_box(&source) {
        Some(given) => std::fs::read(path).is_ok_and(|bytes| bytes == given),
        None => hex(&held) == r.identity,
      },
      Output::Render(page) => {
        let key = crate::graphics_cache::RenderKey {
          page,
          density: if raster {
            Self::raster_density_for_source(&source, page)
          } else {
            0
          },
          ext: if raster {
            ext_from_path(&path.to_string_lossy())
          } else {
            "svg"
          },
          method: if raster {
            Self::raster_method(&source)
          } else {
            ""
          },
        };
        let digest = digests.of(Path::new(&source));
        crate::graphics_cache::cached_output(policy, &source, digest.as_ref(), key)
          .and_then(|cached| digests.content(&cached))
          .is_some_and(|cached| cached == held)
      },
      Output::Made => false,
    }
  }

  /// Whether `name`, stored for the source at `source` (relative to the destination directory), is the name that
  /// source takes (its kept path, or its stem) and the source holds `r`'s bytes, so `r` may share its file. The name
  /// is matched first, and only then is a relative path to a regular file (a link followed to one) read: an absolute
  /// path, which no run stores, or a device or a FIFO, whose read may never end, is reported once (Warning). A source
  /// is not bound to the source directory: a converted image's may lie outside it (issue 995, `\subimport{../A/}`).
  fn vouch(
    r: &Request,
    name: &ResourceName,
    source: &str,
    dirs: &PageDirs,
    cache_file: &str,
    warn: &dyn Fn(String),
    digests: &Digests,
  ) -> bool {
    use latexml_core::util::pathname::{absolute, relative};
    if source.is_empty() {
      return false;
    }
    let relative_path = Path::new(source).components().all(|part| {
      matches!(
        part,
        std::path::Component::Normal(_) | std::path::Component::ParentDir
      )
    });
    let abs = absolute(&Path::new(&dirs.dest_dir).join(source).to_string_lossy());
    let unusable = || {
      warn(format!(
        "The cache {cache_file} gives {} the source {source}, not a file relative to the destination; it is ignored",
        name.dest
      ));
      false
    };
    if !relative_path {
      return unusable();
    }
    let its_name = if r.copy {
      relative(&abs, &absolute(&dirs.source_dir)) == name.dest
    } else {
      Path::new(&abs)
        .file_stem()
        .is_some_and(|stem| format!("{}.{}", stem.to_string_lossy(), r.ext) == name.dest)
    };
    if !its_name {
      return false;
    }
    match std::fs::metadata(&abs).map(|meta| meta.is_file()) {
      Ok(false) => unusable(),
      Ok(true) => digests
        .content(Path::new(&abs))
        .is_some_and(|d| hex(&d) == r.identity),
      Err(_) => false,
    }
  }

  /// A copy's path relative to `dest_dir` when it keeps the source's path relative to the source directory: taken
  /// from the destination directory, it must stay in the site directory (Perl `Post/Graphics.pm` L292-300:
  /// `--sitedirectory`, else `--dest`'s; OXIDIZED_DESIGN_DIVERGENCES #1081, issue 995). Else a generated `xN`.
  fn kept_path(rel: &str, dest_dir: &str, site_dir: &str) -> Option<String> {
    // `rel` is relative like Perl's pathname_relative (→ File::Spec->abs2rel): a
    // source OUTSIDE source_dir comes back as `../…`, never the raw absolute
    // path. A bare `strip_prefix` used to leak the absolute path for a graphic
    // reached through `\subimport*{../A/child/}` (issue #698 class).
    // In the site as written or resolved: a relative `dest_dir` is completed from the working directory, which the OS
    // reports resolved, so a site named through a link holds it only once both are resolved (KNOWN_PERL_ERRORS #1334).
    use latexml_core::util::pathname::{is_contained, is_contained_resolved};
    let target = Self::copy_target(dest_dir, rel);
    ((is_contained(&target, site_dir).is_some()
      || is_contained_resolved(&target, site_dir).is_some())
      && Self::resolves_inside_site_or_dest(&target, site_dir, dest_dir))
    .then(|| rel.to_string())
  }

  /// Where a copy named `rel` is written: the absolute lexical path, as Perl's `pathname_absolute` and
  /// `pathname_copy` make it (`Util/Pathname.pm` L264-266). Joined raw, the system resolved `out/../children`
  /// through a linked `out`.
  fn copy_target(dest_dir: &str, rel: &str) -> String {
    latexml_core::util::pathname::absolute(&PathBuf::from(dest_dir).join(rel).to_string_lossy())
  }

  /// Whether `target`'s real directory (symbolic links resolved, 8.3 names expanded, a directory not made yet resolved
  /// through its existing parent) stays in the real site directory or the real destination directory, both resolved
  /// the same way: a link inside the site directory would otherwise carry the copy out of both (Perl writes through
  /// it; OXIDIZED_DESIGN_DIVERGENCES #1081). Resolving only the target, a destination not made yet stayed lexical and
  /// a Windows `RUNNER~1` destination held none of its own images.
  fn resolves_inside_site_or_dest(target: &str, site_dir: &str, dest_dir: &str) -> bool {
    use latexml_core::util::pathname::is_contained_resolved;
    is_contained_resolved(target, site_dir).is_some()
      || is_contained_resolved(target, dest_dir).is_some()
  }

  /// Copy `source` to `rel` in `dest_dir` ([`Self::copy_target`]), unless it is the source itself.
  fn copy_file(source: &str, dest_dir: &str, rel: &str) -> Option<()> {
    let abs_dest = PathBuf::from(Self::copy_target(dest_dir, rel));
    if let Some(parent) = abs_dest.parent() {
      std::fs::create_dir_all(parent).ok()?;
    }
    // Copy the file atomically (skip if same path) so parallel render workers
    // referencing the same image never race on a truncated destination.
    if !crate::writer::same_file(Path::new(source), &abs_dest) {
      match Self::with_view_box(source) {
        Some(given) => crate::writer::write_atomic(&abs_dest, &given).ok()?,
        None => crate::writer::copy_atomic(Path::new(source), &abs_dest).ok()?,
      }
    }
    Some(())
  }

  /// The `viewBox` an author's SVG lacks: without it a browser cuts the drawing to the size it is shown at (1603.04467,
  /// 1310.7729, 1009.2492, 2505.14566).
  fn implied_view_box(source: &str) -> Option<String> {
    use latexml_core::util::image::{read_svg_root_tag, svg_implied_view_box};
    ext_from_path(source)
      .eq("svg")
      .then(|| read_svg_root_tag(Path::new(source)))?
      .and_then(|tag| svg_implied_view_box(&tag))
  }

  /// The bytes of an author's SVG with the `viewBox` it lacks; `None` where it lacks none.
  fn with_view_box(source: &str) -> Option<Vec<u8>> {
    let view_box = Self::implied_view_box(source)?;
    let bytes = std::fs::read(source).ok()?;
    latexml_core::util::image::with_svg_root_attrs(&bytes, &[("viewBox", view_box)])
  }

  /// Extract `page=N` from graphicx options string.
  /// Returns 1-based page number (matching graphicx convention), or None.
  fn parse_page_option(options: &str) -> Option<u32> {
    for opt in options.split(',') {
      let opt = opt.trim();
      if let Some((key, val)) = opt.split_once('=') {
        if key.trim() == "page" {
          // Strip braces: page={2} → 2
          let val = val.trim().trim_matches('{').trim_matches('}');
          return val.parse::<u32>().ok();
        }
      }
    }
    None
  }

  /// Try to convert a PDF to plain SVG, preserving vector content. Returns
  /// `true` on success. Tracks upstream brucemiller/LaTeXML#902.
  ///
  /// Caller decides when to attempt this — only for PDF sources below a
  /// file-size threshold (`should_try_svg_path`), because vector converters
  /// on large or path-heavy PDFs can produce massive output (>100 MB).
  /// On any failure the function returns `false` and the worker falls back
  /// to the raster (PNG) path — so a PDF that no vector tool can handle is
  /// never lost, just rasterized instead.
  ///
  /// `page` is 1-based (graphicx convention); `dest` is the job's private staged file.
  ///
  /// Each converter is guarded by a **hard timeout** (15 s default; see
  /// `svg_convert_timeout_secs`) and an output-size cap
  /// (`MAX_SVG_OUTPUT_BYTES`): a converter still running after the deadline
  /// is SIGKILLed, and oversized output is discarded — either way we fall
  /// through to the next converter, then to raster. A mutool render holding a CMYK JPEG is
  /// redrawn by pdftocairo, or kept for the caller to refuse where pdftocairo fails.
  fn convert_image_svg(source: &str, dest: &str, page: Option<u32>) -> bool {
    let alias = Self::reachable_source(source);
    let source = Self::file_arg(
      alias
        .as_ref()
        .and_then(|a| a.path().to_str())
        .unwrap_or(source),
    );
    let source = &*source;
    // Try the two fast vector converters in order of measured speed +
    // gzip-compressibility on the canvas slow-tail. Each is gated by
    // `MAX_SVG_OUTPUT_BYTES`; pathological vector-heavy PDFs (e.g.
    // R-Graphics `W.pdf`) can emit >100 MB SVG which we discard so the
    // caller falls back to raster.
    //
    // Order (subprocess; library license doesn't propagate):
    //   1. mutool (MuPDF CLI) — fastest, plus ~4× more gzip-compressible SVG output than pdftocairo
    //      (1.5 MB vs 6.0 MB gz on matplotlib scatter).
    //   2. pdftocairo (poppler) — universally available with TeX Live; parses vector PDFs directly,
    //      so it's fast even on the inputs that make ImageMagick/gs rasterization crawl.
    //
    // A heavyweight third resort (inkscape) was removed deliberately: it
    // pulls a GTK/X11 stack, is 20-40× slower, and is timeout-prone, while
    // adding no real coverage — when both converters above fail, the worker
    // rasterizes to PNG anyway.
    if !Self::convert_image_svg_mutool(source, dest, page) {
      return Self::convert_image_svg_pdftocairo(source, dest, page);
    }
    // mutool 1.27 writes a CMYK image as a 4-component JPEG of plain CMYK under an Adobe marker, which
    // browsers paint inverted (1611.08097, ar5iv issue 361); pdftocairo writes it as an RGB PNG. Where
    // pdftocairo fails, mutool's render stays for the caller to refuse (`svg_has_cmyk_jpeg`, OD #1034).
    if !std::fs::read(dest).is_ok_and(|bytes| svg_has_cmyk_jpeg(&String::from_utf8_lossy(&bytes))) {
      return true;
    }
    let cairo = crate::writer::Staged::beside(Path::new(dest));
    let cairo_path = cairo.path().to_string_lossy();
    if Self::convert_image_svg_pdftocairo(source, &cairo_path, page) {
      let _ = cairo.install(Path::new(dest));
    }
    true
  }

  /// mutool states its root's `width`/`height` in bare bp, which a browser reads as px, 3/4 of TeX's size: give them
  /// their unit, as pdftocairo does. `false` where the file has no root to write to.
  fn root_size_in_points(path: &Path) -> bool {
    use latexml_core::util::image::{svg_attr_value, svg_root_tag, with_svg_root_attrs};
    let Ok(bytes) = std::fs::read(path) else {
      return false;
    };
    let text = String::from_utf8_lossy(&bytes);
    let Some(tag) = svg_root_tag(&text) else {
      return false;
    };
    let attrs: Vec<(&str, String)> = ["width", "height"]
      .into_iter()
      .filter_map(|name| {
        let bare = svg_attr_value(tag, name)?.trim();
        bare.parse::<f64>().ok()?;
        Some((name, format!("{bare}pt")))
      })
      .collect();
    with_svg_root_attrs(&bytes, &attrs).is_some_and(|sized| std::fs::write(path, sized).is_ok())
  }

  /// Maximum acceptable SVG output size from a vector conversion. Above
  /// this we discard the SVG and force the raster fallback — it's nearly
  /// always cheaper to ship a 30 KB PNG than a 100 MB SVG even when both
  /// are technically valid. Tuned from observed cases: well-behaved
  /// matplotlib plots are ~500 KB - 2 MB; W.pdf-class explodes to
  /// 70-115 MB across all known PDF→SVG tools.
  const MAX_SVG_OUTPUT_BYTES: u64 = 8 * 1024 * 1024; // 8 MB

  fn svg_output_too_large(path: &str) -> bool {
    std::fs::metadata(path)
      .map(|md| md.len() > Self::MAX_SVG_OUTPUT_BYTES)
      .unwrap_or(false)
  }
  /// `mutool convert -F svg` (MuPDF CLI) — first-choice SVG vector
  /// converter. Faster than `pdftocairo -svg` on vector-heavy PDFs
  /// (~2×), AND produces output that gzip-compresses ~4× better when
  /// served as `.svgz`. Subprocess invocation — no MuPDF code linked.
  ///
  /// Measured 2026-05-12 on matplotlib AugmentedMSRA10K…pos.pdf:
  ///   pdftocairo -svg: 1.17 s, 29.9 MB raw, 6.0 MB gz
  ///   mutool convert:  0.52 s, 29.7 MB raw, 1.5 MB gz
  ///
  /// mutool's `convert` names its output by a printf-style `%d`, its OUTPUT page counter from 1
  /// (mutool 1.27: `-o pg%d.svg f.pdf 2` writes `pg1.svg`; without `%d` it inserts the counter
  /// anyway), so the one page lands in `page1.svg` of a private directory beside `dest` (same
  /// filesystem: the rename stays atomic), removed whatever mutool wrote. Naming the file for
  /// the source page left page ≥ 2 in the destination and to pdftocairo (2305.12780, 1906.10268,
  /// 2406.07459, 2406.14311, 1709.02311). The directory is named after `dest`'s
  /// [bounded](crate::writer::bounded_name) name: a long one took it past NAME_MAX, and pdftocairo
  /// drew the figure instead.
  fn convert_image_svg_mutool(source: &str, dest: &str, page: Option<u32>) -> bool {
    let dest_path = Path::new(dest);
    let parent = dest_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = crate::writer::bounded_name(
      dest_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image"),
    );
    // `create_dir`, not `create_dir_all`: an existing directory is another job's or a killed
    // run's, and the next tag is tried (a failure here would hand the figure to pdftocairo).
    let tmp_dir = loop {
      let dir = parent.join(format!(
        ".{}.{}.mutool_svg",
        stem,
        Self::unique_staging_tag()
      ));
      match std::fs::create_dir(&dir) {
        Ok(()) => break dir,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
        Err(_) => return false,
      }
    };
    let _on_exit = latexml_core::watchdog::remove_on_exit(&tmp_dir);
    let tmp_actual = tmp_dir.join("page1.svg");
    let p1 = page.map(|p| p.max(1)).unwrap_or(1);
    let mut cmd = std::process::Command::new("mutool");
    cmd
      .arg("convert")
      .arg("-F")
      .arg("svg")
      .arg("-o")
      .arg(tmp_dir.join("page%d.svg"))
      .arg(source)
      .arg(p1.to_string());
    let timeout = std::time::Duration::from_secs(Self::svg_convert_timeout_secs());
    let ok = Self::run_with_timeout(cmd, timeout).is_ok_and(|status| status.success())
      && std::fs::metadata(&tmp_actual).is_ok_and(|md| md.len() <= Self::MAX_SVG_OUTPUT_BYTES)
      && Self::root_size_in_points(&tmp_actual);
    let installed = ok && std::fs::rename(&tmp_actual, dest).is_ok();
    let _ = std::fs::remove_dir_all(&tmp_dir);
    installed
  }

  /// `pdftocairo -svg` rasterizes the page's vector content to SVG via
  /// poppler/cairo — the second-choice vector converter after mutool, and
  /// universally available with TeX Live. Returns true ONLY if the output
  /// is reasonably-sized; otherwise we discard it and the caller falls
  /// through to the raster (PNG) path.
  fn convert_image_svg_pdftocairo(source: &str, dest: &str, page: Option<u32>) -> bool {
    let mut cmd = std::process::Command::new("pdftocairo");
    cmd.arg("-svg");
    if let Some(p) = page {
      let p1 = p.max(1);
      cmd
        .arg("-f")
        .arg(p1.to_string())
        .arg("-l")
        .arg(p1.to_string());
    } else {
      cmd.arg("-f").arg("1").arg("-l").arg("1");
    }
    cmd.arg(source).arg(dest);
    let timeout = std::time::Duration::from_secs(Self::svg_convert_timeout_secs());
    match Self::run_with_timeout(cmd, timeout) {
      Ok(status) => {
        if !(status.success() && Path::new(dest).exists()) {
          let _ = std::fs::remove_file(dest);
          return false;
        }
        if Self::svg_output_too_large(dest) {
          let _ = std::fs::remove_file(dest);
          return false;
        }
        true
      },
      Err(_) => {
        let _ = std::fs::remove_file(dest);
        false
      },
    }
  }

  /// Hard timeout (seconds) for a vector-SVG converter subprocess (mutool /
  /// pdftocairo). Overridable via the `LATEXML_SVG_CONVERT_TIMEOUT_SECS`
  /// environment variable for debugging; defaults to 15 s — enough for all
  /// benign vector-authored plots we've measured (< 1 s typical), strict
  /// enough to cut off the Fade.pdf-class 40 s+ runaway cases.
  fn svg_convert_timeout_secs() -> u64 { SVG_CONVERT_TIMEOUT_SECS.unwrap_or(15) }

  /// Run `cmd` and enforce a wall-clock timeout. Returns its status on
  /// clean exit, else whether it was killed or never started. Polls every 50 ms — cheap compared to the subprocess cost.
  ///
  /// On Unix, each child runs in its OWN session (setsid via pre_exec)
  /// so a timeout kill targets the entire process group with `killpg`.
  /// Without that, ImageMagick's `convert` was spawning `gs` and dying
  /// on SIGKILL while leaving gs orphaned — those gs processes held on
  /// for 10+ minutes per pathological PDF and stalled large sandbox
  /// runs. The same hardening protects mutool / pdftocairo.
  fn run_with_timeout(
    mut cmd: std::process::Command,
    timeout: std::time::Duration,
  ) -> Result<std::process::ExitStatus, NoImage> {
    // Capture the program name for the failure diagnostic before `cmd` is moved.
    let prog = cmd.get_program().to_string_lossy().into_owned();
    // stdout is uninteresting (null); stderr is PIPED so a converter's error text
    // (gs `/undefinedfilename`, an ImageMagick policy block, a missing delegate)
    // can be surfaced into the failed_to_convert Error. A draining reader thread
    // (below) keeps the child from blocking on a full stderr pipe.
    cmd
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::piped());
    #[cfg(unix)]
    {
      use std::os::unix::process::CommandExt;
      // The spawning process, read before the fork: the child below checks it is still its parent.
      #[cfg(target_os = "linux")]
      let spawner = std::process::id() as libc::pid_t;
      // SAFETY: setsid(2) is async-signal-safe and is the documented way
      // to make a child process group leader between fork() and exec().
      unsafe {
        cmd.pre_exec(move || {
          // SAFETY: same as above — async-signal-safe call permitted here.
          if libc::setsid() == -1 {
            // Fall back: setpgid(0, 0). If both fail we proceed anyway.
            let _ = libc::setpgid(0, 0);
          }
          // Die-with-watcher: `setsid` detaches this converter from every
          // process group, so if the process running `run_with_timeout` is
          // itself killed (e.g. the LSP server SIGKILLs a preempted body
          // child mid-post-processing), nothing would ever time out or kill
          // a runaway gs/convert — the exact orphan pathology this
          // function's group-kill solves, reintroduced one level up.
          // PR_SET_PDEATHSIG makes the kernel SIGKILL the converter when its
          // spawning thread dies; it survives execve, so setting it here
          // (between fork and exec) covers the exec'd tool. Linux-only —
          // elsewhere the orphan window simply remains. prctl is
          // async-signal-safe. Guard the fork→prctl race: if the watcher
          // died before prctl took effect we are already reparented (to
          // init or a subreaper) — exit instead of running unwatched. The
          // test is "is my parent still the spawner", not "is my parent 1":
          // as a container's entrypoint `latexml_oxide` is itself PID 1, and
          // `== 1` made every converter exit 127 there, so every PDF/EPS
          // figure failed to convert in the 0.8.0 images (witness 1805.04904);
          // a subreaper is not PID 1 either.
          #[cfg(target_os = "linux")]
          {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            if reparented(spawner, libc::getppid()) {
              libc::_exit(127);
            }
          }
          Ok(())
        });
      }
    }
    let mut child = match cmd.spawn() {
      Ok(c) => c,
      Err(e) => {
        // Spawn failure is the "converter not installed / not on PATH" case
        // (e.g. `gs` absent in a minimal image): record it so the Error names
        // the missing tool instead of a bare "failed to convert". When the
        // binary is simply absent, append the package/install hint so the user
        // learns which dependency to install (these tools are NOT bundled — the
        // host provides them).
        let mut msg = format!("could not start `{prog}`: {e}");
        if e.kind() == std::io::ErrorKind::NotFound {
          if let Some(hint) = missing_tool_hint(&prog) {
            msg.push_str(" — ");
            msg.push_str(hint);
          }
        }
        record_converter_diag(msg);
        return Err(NoImage::NotStarted);
      },
    };
    // Drain stderr concurrently into a bounded (8 KiB) buffer so the child never
    // blocks on a full pipe; joined after it exits.
    // The drained text comes back over a channel so the parent can WAIT
    // BOUNDED: a converter descendant that survives the kill while holding
    // stderr open must not hang the worker past the timeout (the reader
    // thread is simply abandoned; it exits at pipe EOF).
    let (stderr_tx, stderr_rx) = std::sync::mpsc::channel::<String>();
    // BUILDER + handled error, never a bare `spawn` (which panics on EAGAIN
    // under fleet thread exhaustion — the `worker_panicked` regression that
    // aborted graphics on ~10 sandbox papers). A failed drain is harmless:
    // the drained text is delivered over `stderr_rx`, and this handle is only
    // read as `.is_some()` below, so `None` just means "no captured stderr".
    let stderr_reader = child.stderr.take().and_then(|mut se| {
      std::thread::Builder::new()
        .name("gfx-stderr-drain".into())
        .spawn(move || {
          use std::io::Read;
          let mut kept: Vec<u8> = Vec::new();
          let mut chunk = [0u8; 4096];
          loop {
            match se.read(&mut chunk) {
              Ok(0) => break,
              Ok(n) => {
                if kept.len() < 8192 {
                  let room = 8192 - kept.len();
                  kept.extend_from_slice(&chunk[..n.min(room)]);
                }
              },
              // EINTR is not EOF — treating it as terminal stopped the drain
              // and let a chatty converter block on the full pipe.
              Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
              Err(_) => break,
            }
          }
          let _ = stderr_tx.send(String::from_utf8_lossy(&kept).trim().to_string());
        })
        // A failed spawn (EAGAIN under fleet thread exhaustion) must not panic
        // as the bare `spawn` did (the `worker_panicked` regression). Flag it
        // (`Warn!` is captured on this worker and replayed by the main thread)
        // and degrade to None: the child still runs and the conversion is
        // unaffected, only its stderr goes uncaptured.
        .map_err(|e| {
          Warn!(
            "imageprocessing",
            "stderr_drain",
            "Graphics: stderr capture thread not spawned ({}); converter stderr not captured",
            e
          );
        })
        .ok()
    });
    let pid = child.id();
    let kill_on_exit = latexml_core::watchdog::kill_pid_on_exit(pid, true);
    let kill_group = || {
      #[cfg(unix)]
      {
        // SIGTERM the whole group first (graceful), then SIGKILL after
        // a brief grace if the leader is still alive. This matches what
        // `timeout(1) --kill-after` does for the bench script's outer
        // guard.
        latexml_core::watchdog::signal_group_term(pid);
        std::thread::sleep(std::time::Duration::from_millis(200));
        latexml_core::watchdog::kill_pid(pid, true);
      }
      #[cfg(windows)]
      {
        // Windows analogue of the killpg group-kill: `taskkill /T` walks
        // the child-process tree from the given PID, so a timed-out
        // `magick` also takes down the `gs` it spawned (the exact orphan
        // scenario the Unix setsid+killpg design exists for).
        latexml_core::watchdog::kill_pid(pid, true);
      }
      #[cfg(not(any(unix, windows)))]
      {
        // Other platforms: best-effort PID kill only (child.kill() below).
        let _ = pid;
      }
    };
    let start = std::time::Instant::now();
    let status = loop {
      match child.try_wait() {
        Ok(Some(status)) => break Some(status),
        Ok(None) => {
          if start.elapsed() >= timeout {
            kill_group();
            let _ = child.kill();
            let _ = child.wait();
            break None;
          }
          std::thread::sleep(std::time::Duration::from_millis(50));
        },
        Err(_) => {
          kill_group();
          let _ = child.kill();
          let _ = child.wait();
          break None;
        },
      }
    };
    // Child is now reaped on every exit path of the loop above; unregister its
    // PID before waiting up to 10 s on stderr drain so a reused PID/PGID cannot
    // be signaled if the watchdog fires during drain.
    drop(kill_on_exit);
    // Join the stderr drainer and record a diagnostic. gs can print a fatal
    // error (e.g. `/undefinedfilename` under an AppArmor denial) to stderr yet
    // still exit 0, so a non-empty stderr is always worth surfacing — not only
    // on a non-zero exit.
    let stderr_text = if stderr_reader.is_some() {
      // Exited child → EOF imminent; killed child → give the drain a short
      // grace, then abandon the reader rather than hang the worker.
      let grace = if status.is_some() {
        std::time::Duration::from_secs(10)
      } else {
        std::time::Duration::from_secs(2)
      };
      stderr_rx.recv_timeout(grace).unwrap_or_default()
    } else {
      String::new()
    };
    if !stderr_text.is_empty() {
      // Flatten newlines: gs prints `Error: ...` at column 0 mid-diagnostic,
      // which would inflate line-anchored ^Error: log counts.
      let flat = stderr_text.replace('\n', "; ");
      record_converter_diag(format!("`{prog}`: {flat}"));
    } else if status.map(|s| !s.success()).unwrap_or(true) {
      let how = match status {
        Some(s) => format!("exited {s}"),
        None => format!("timed out after {}s / killed", timeout.as_secs()),
      };
      record_converter_diag(format!("`{prog}`: {how}, no stderr"));
    }
    status.ok_or(NoImage::Failed)
  }

  /// The SVG viewport in pixels — the root `width`/`height`, else the `viewBox`
  /// extent (issue #696). `None` when the geometry can't be recovered, so
  /// callers omit the dimension attributes entirely (a browser then sizes the
  /// image itself, which beats writing a wrong number).
  ///
  /// Delegates to `latexml_core::util::image`, which owns the SVG root-tag
  /// parsing for both the engine and this pass — Perl likewise keeps one
  /// `Util::Image` shared by `Core` and `Post`. The former local parser read
  /// only double-quoted attributes, matched `stroke-width` as `width`, and
  /// truncated units (`10cm` → 10 px); it also slurped the entire file to find
  /// a root tag that lives in its first few hundred bytes. Witness for the
  /// bounded, lossy read: 1307.4573 (xfig-pstex_t paper, multi-byte characters
  /// in the SVG preamble) — a FATAL_101 panic when a fixed 2048-byte slice cut
  /// a UTF-8 sequence.
  fn read_svg_dimensions(path: &str) -> Option<(u32, u32)> {
    latexml_core::util::image::read_svg_viewport_px(Path::new(path))
  }

  /// A raster's pixels per inch, as the engine sizes its box (`image::graphic_dpi`, which gives the Warning there).
  fn raster_ppi(source: &str) -> (f64, f64) {
    use latexml_core::util::image;
    let (w, h) = image::read_image_dimensions(Path::new(source)).unwrap_or_default();
    image::graphic_dpi(source, (f64::from(w), f64::from(h)), false)
  }

  /// Whether `source` is drawn (PDF, PostScript), by its content whatever its name (cond-mat0603250's `loop.pstex`),
  /// else as `its_type` says.
  fn is_drawn(source: &str, its_type: bool) -> bool {
    match latexml_core::util::image::graphic_content(Path::new(source)) {
      Some(GraphicContent::Pdf | GraphicContent::PostScript) => true,
      Some(GraphicContent::Raster) => false,
      None => its_type,
    }
  }

  /// Decide whether the vector-SVG path should be attempted for this PDF
  /// source.
  ///
  /// Two modes, in priority order:
  ///
  /// 1. **Explicit threshold** (`threshold_kb > 0`): legacy `--graphics-svg-threshold-kb N`
  ///    behaviour — try SVG for PDFs at most `N` KB. Preserved for back-compat and as the manual
  ///    override of the automatic bound.
  /// 2. **Auto default** (`threshold_kb == 0`): try SVG for PDFs at most 500 KiB, raster-bearing
  ///    ones included: their labels, axes and curves stay vector and the image is embedded at its
  ///    own resolution (after PR 816; a raster-only PDF becomes an SVG wrapping its image).
  ///
  /// `LATEXML_GRAPHICS_VECTOR_AUTO_OFF=1` disables the auto default only;
  /// the explicit-threshold path stays active.
  ///
  /// Safety net: a converter that fails, times out or emits more than
  /// `MAX_SVG_OUTPUT_BYTES` (8 MB) of SVG falls back to the raster path, as does an SVG
  /// that draws a raster larger than its pixels (`svg_enlarged_raster`).
  fn should_try_svg_path(source: &str, threshold_kb: u32) -> bool {
    if !source.to_lowercase().ends_with(".pdf") {
      return false;
    }
    if threshold_kb > 0 {
      // Legacy explicit-threshold path: bytes-only decision.
      return match std::fs::metadata(source) {
        Ok(md) => md.len() <= (threshold_kb as u64) * 1024,
        Err(_) => false,
      };
    }
    // Auto-detect path. Honour the opt-out.
    if Self::vector_auto_detect_disabled() {
      return false;
    }
    let len = match std::fs::metadata(source) {
      Ok(md) => md.len(),
      Err(_) => return false,
    };
    // The 500 KiB input cap bounds the conversion work; the converters'
    // timeout and the output cap bound the rest.
    const AUTO_MAX_BYTES: u64 = 500 * 1024;
    len <= AUTO_MAX_BYTES
  }

  /// Has `LATEXML_GRAPHICS_VECTOR_AUTO_OFF` been set? Memoised on
  /// first call so the env var is read once.
  fn vector_auto_detect_disabled() -> bool {
    use std::sync::OnceLock;
    static CELL: OnceLock<bool> = OnceLock::new();
    *CELL.get_or_init(|| {
      matches!(
        std::env::var("LATEXML_GRAPHICS_VECTOR_AUTO_OFF")
          .ok()
          .as_deref()
          .map(|s| s.trim()),
        Some("1") | Some("true") | Some("yes")
      )
    })
  }

  /// The density page `page` (graphicx's, from 1; the first where it names none) of `source` is rendered at.
  fn raster_density_for_source(source: &str, page: Option<u32>) -> u32 {
    Self::raster_density_for(source, page, None)
  }

  /// The density `source` is rendered at, or the `(width, height)` part of it, in bp.
  fn raster_density_for(source: &str, page: Option<u32>, part: Option<(f64, f64)>) -> u32 {
    // `LATEXML_RASTER_DENSITY` overrides the default DPI globally for
    // benchmarking and quality/perf tradeoff exploration. Clamped to
    // [50, 600]. Unset → `DEFAULT_RASTER_DENSITY` (120; Perl's `$DPI` is 100, `Util/Image.pm` L37).
    let base = std::env::var("LATEXML_RASTER_DENSITY")
      .ok()
      .and_then(|s| s.parse::<u32>().ok())
      .map(|d| d.clamp(50, 600))
      .unwrap_or(Self::DEFAULT_RASTER_DENSITY);
    // The page box of a drawn source by its content, as `drawn` is decided (a PDF saved as `.pstex` is capped too),
    // else by its name.
    let source_lc = source.to_lowercase();
    let content = latexml_core::util::image::graphic_content(Path::new(source)).or_else(|| {
      if [".eps", ".epsi", ".epsf", ".ps", ".ai"]
        .iter()
        .any(|ext| source_lc.ends_with(ext))
      {
        Some(GraphicContent::PostScript)
      } else if source_lc.ends_with(".pdf") {
        Some(GraphicContent::Pdf)
      } else {
        None
      }
    });
    let page_box = match content {
      Some(GraphicContent::PostScript) => read_postscript_bounding_box(source),
      Some(GraphicContent::Pdf) => {
        latexml_core::util::image::read_pdf_page_box(Path::new(source), page.unwrap_or(1))
      },
      _ => None,
    };
    let Some((w_pt, h_pt)) = part.or(page_box) else {
      return base;
    };
    let max_pt = w_pt.max(h_pt);
    if max_pt <= 0.0 {
      return base;
    }

    let max_density = ((Self::MAX_RASTER_DIMENSION_PX as f64) * 72.0 / max_pt).floor() as u32;
    base.min(max_density.max(1))
  }

  /// Whether to attempt the poppler `pdftocairo --png` fast-path for a PDF
  /// source. The page argument cooperates with pdftocairo's 1-based
  /// `-f`/`-l` page selector. Empirical: for vector-heavy PDFs (e.g.
  /// R-Graphics output) `pdftocairo` rasterizes 25× faster than
  /// ImageMagick-via-Ghostscript and produces a clean PNG, where the
  /// vector-SVG path explodes to >100 MB and `convert`/`gs` runs into
  /// tens of seconds on a single page.
  fn should_try_pdf_cairo_path(source: &str) -> bool { source.to_lowercase().ends_with(".pdf") }

  /// Process- and thread-unique tag for dotfile staging paths beside `dest`.
  /// Using PID + monotonic counter avoids same-tick collisions under parallel
  /// graphics workers or coarse OS clocks.
  fn unique_staging_tag() -> String {
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{}-{}", std::process::id(), seq)
  }

  /// Rasterize a PDF via the `mutool draw` subprocess (MuPDF CLI).
  /// ~1.7× faster than `pdftocairo` on vector-heavy matplotlib /
  /// pgfplots scatter PDFs (the canvas slow-tail).
  ///
  /// Subprocess invocation only — we do NOT link the MuPDF C library
  /// or the `mupdf-rs` Rust crate into our binary, so MuPDF's AGPL-3.0
  /// license does not propagate. Same legal pattern as invoking
  /// `/bin/git` or `ffmpeg` from a non-GPL program.
  ///
  /// Measured 2026-05-12 on AugmentedMSRA10KExperimentVIIIpos.pdf
  /// (894 KB matplotlib scatter):
  ///   mutool draw:    0.48 s
  ///   pdftocairo:     0.86 s
  ///
  /// Ok only when the destination file was actually written.
  /// Optional dep: graceful fallthrough when `mutool` is not on PATH.
  fn convert_pdf_via_mutool(
    source: &str,
    dest: &str,
    density: u32,
    page: Option<u32>,
  ) -> Result<(), NoImage> {
    Self::convert_via(dest, 20, |image| {
      let mut cmd = std::process::Command::new("mutool");
      cmd
        .arg("draw")
        .arg("-o")
        .arg(image)
        .arg("-r")
        .arg(density.to_string())
        .args(["-F", "png"])
        .arg(source)
        .arg(page.unwrap_or(1).max(1).to_string());
      cmd
    })
  }

  /// Rasterize a PDF directly via `pdftocairo --png`. Much faster than
  /// `convert`/Ghostscript for vector-heavy PDFs. Ok only when
  /// the destination file was actually written.
  fn convert_pdf_via_pdftocairo(
    source: &str,
    dest: &str,
    density: u32,
    page: Option<u32>,
  ) -> Result<(), NoImage> {
    // graphicx's page is 1-based, as pdftocairo's; without one the first (Perl's and `convert`'s `[0]`).
    let page = page.unwrap_or(1).max(1).to_string();
    Self::convert_via(dest, 20, |image| {
      let mut cmd = std::process::Command::new("pdftocairo");
      cmd
        .args(["-singlefile", "-png", "-r"])
        .arg(density.to_string())
        .args(["-f", &page, "-l", &page])
        .arg(source)
        // (it adds the `.png` itself)
        .arg(image.with_extension(""));
      cmd
    })
  }

  /// Run the converter that `command` makes for a private file beside `dest`, for `seconds` at most, and install what it
  /// writes there as `dest`.
  fn convert_via(
    dest: &str,
    seconds: u64,
    command: impl FnOnce(&Path) -> std::process::Command,
  ) -> Result<(), NoImage> {
    let staged = crate::writer::Staged::beside(Path::new(dest));
    let status = Self::run_with_timeout(
      command(staged.path()),
      std::time::Duration::from_secs(seconds),
    )?;
    if status.success() && staged.install(Path::new(dest)).is_ok() {
      Ok(())
    } else {
      Err(NoImage::Failed)
    }
  }

  /// On Windows, a short-named link (or copy) of `source` in the temporary directory, never the user's project, when
  /// its full path reaches MAX_PATH (260): the converters (ImageMagick, mutool, Ghostscript) cannot open such a path,
  /// and a figure name of ~220 characters in a temp directory reaches it. Removed when dropped, or by an exit's sweep.
  #[cfg(windows)]
  fn reachable_source(source: &str) -> Option<crate::writer::Staged> {
    use crate::writer::WINDOWS_MAX_PATH as MAX_PATH;
    if std::path::absolute(source).map_or(true, |p| p.as_os_str().len() < MAX_PATH) {
      return None;
    }
    let alias = crate::writer::Staged::alias(Path::new(source)).ok()?;
    // A temporary directory that long leaves the long path, as before: no shorter one is ours to write.
    (alias.path().as_os_str().len() < MAX_PATH).then_some(alias)
  }

  /// Elsewhere a path of any length opens: `None`.
  #[cfg(not(windows))]
  fn reachable_source(_source: &str) -> Option<crate::writer::Staged> { None }

  /// `source` as a converter's argument: a relative name led by `./`, so that a source file named `-o.pdf` or
  /// `|cmd.pdf` is a file to mutool, pdftocairo and Ghostscript (no option) and to ImageMagick (no pipe).
  fn file_arg(source: &str) -> std::borrow::Cow<'_, str> {
    match Path::new(source).components().next() {
      Some(std::path::Component::Normal(_)) => Path::new(".")
        .join(source)
        .to_string_lossy()
        .into_owned()
        .into(),
      _ => source.into(),
    }
  }

  /// The pixels per inch a source's image has: the `density` a drawn one is rendered at, else its own.
  fn source_ppi(source: &str, density: u32) -> (f64, f64) {
    if Self::is_drawn(source, false) {
      (f64::from(density), f64::from(density))
    } else {
      Self::raster_ppi(source)
    }
  }

  /// Make `job`'s image from another file of the graphic's name: an SVG copied where the job may write one, a raster of
  /// the destination's type copied, anything else drawn, then cropped and turned.
  fn show_stand_in(job: &ConvertJob, other: &StandIn) -> Option<ConvertOutcome> {
    let source = other.source.as_str();
    let ext = ext_from_path(source);
    if ext == "svg"
      && let Some((rel, abs)) = &job.svg_paths
    {
      let staged = crate::writer::Staged::beside(Path::new(abs));
      let mut bytes = Self::with_view_box(source).or_else(|| std::fs::read(source).ok())?;
      let mut raw_dims = Self::read_svg_dimensions(source);
      // (one in another encoding, or with no size of its own, is shown whole)
      if let (Ok(text), Some(mut size)) = (std::str::from_utf8(&bytes), raw_dims)
        && !other.ops.is_empty()
      {
        let mut text = text.to_string();
        for op in &other.ops {
          if let Some((framed, cut)) = Self::frame_svg(&text, size, op) {
            text = framed;
            // (the size before a turn, which the display size applies)
            if latexml_core::util::image::is_crop(op) {
              size = cut;
            }
          }
        }
        bytes = text.into_bytes();
        raw_dims = Some(size);
      }
      std::fs::write(staged.path(), bytes).ok()?;
      staged.install(Path::new(abs)).ok()?;
      return Some(ConvertOutcome {
        job_id:   job.job_id,
        imagesrc: Some(rel.clone()),
        raw_dims: raw_dims.map(exact),
        ppi:      SVG_PPI,
      });
    }
    let dest = Path::new(&job.abs_dest_str);
    if crate::writer::same_file(Path::new(source), dest) {
      return None;
    }
    let staged = crate::writer::Staged::beside(dest);
    let stage = staged.path().to_string_lossy();
    let page = job.page.filter(|_| Self::is_drawn(source, false));
    let made = if ext == ext_from_path(&job.abs_dest_str) {
      std::fs::copy(source, &*stage).is_ok()
    } else {
      let density = Self::raster_density_for_source(source, page);
      Self::convert_image(source, &stage, density, page, None)
        != crate::graphics_cache::Rendered::Failed
    };
    let mut raw_dims = Self::read_image_dimensions(&stage).filter(|_| made)?;
    if let Some(size) =
      Self::transform_raster_inplace(&stage, &other.ops, other.ppi.0 / 72.0).ok()?
    {
      raw_dims = size;
    }
    staged.install(dest).ok()?;
    Some(ConvertOutcome {
      job_id:   job.job_id,
      imagesrc: Some(job.rel_dest.clone()),
      raw_dims: Some(exact(raw_dims)),
      ppi:      other.ppi,
    })
  }

  /// Convert a graphics file using ImageMagick's `convert` command.
  /// Perl: image_graphicx_complex via Image::Magick / convert CLI.
  /// `page` is 1-based (graphicx convention); converted to 0-based for ImageMagick.
  /// `dest` is the job's private staged file (`writer::Staged`), as for [`Self::convert_image_svg`]:
  /// the converters write and remove it freely, and the worker installs it.
  /// `window` is the part of a PostScript file to draw, which Ghostscript alone can.
  fn convert_image(
    source: &str,
    dest: &str,
    density: u32,
    page: Option<u32>,
    window: Option<Window>,
  ) -> crate::graphics_cache::Rendered {
    use crate::graphics_cache::Rendered;
    let alias = Self::reachable_source(source);
    let source = Self::file_arg(
      alias
        .as_ref()
        .and_then(|a| a.path().to_str())
        .unwrap_or(source),
    );
    let source = &*source;
    // A MetaPost figure that leaves its fonts to dvips is converted from a copy that holds them, as dvips would give
    // them (`postscript_fonts`, OXIDIZED_DESIGN #587; gr-qc0001079, math0102124).
    let with_fonts = crate::postscript_fonts::with_downloaded_fonts(source, dest);
    // (the copy is removed when `with_fonts` drops, on every path)
    let made = Self::convert_image_from(
      with_fonts
        .as_ref()
        .and_then(|copy| copy.path().to_str())
        .unwrap_or(source),
      dest,
      density,
      page,
      window,
    );
    if made && with_fonts.is_some_and(|copy| copy.lacks_font) {
      Rendered::Partial
    } else {
      made.into()
    }
  }

  /// [`Self::convert_image`] of the file `source` as it is, a drawn one at `density`.
  fn convert_image_from(
    source: &str,
    dest: &str,
    density: u32,
    page: Option<u32>,
    window: Option<Window>,
  ) -> bool {
    // Build the source argument with optional page selector
    // Perl: image_read reads "$source[$page]" where $page = ($page // 1) - 1
    let source_arg = if let Some(p) = page {
      format!("{}[{}]", source, p.saturating_sub(1))
    } else {
      // No page specified: use [0] for PDFs to avoid converting all pages
      if source.to_lowercase().ends_with(".pdf") {
        format!("{}[0]", source)
      } else {
        source.to_string()
      }
    };
    // PostScript is drawn by Ghostscript directly, as dvips draws it, whatever its `%%Orientation:` says: an unturned
    // landscape plot lies on its side here as in its PDF (astro-ph0103041 NickMorgan.fig2.ps; DG 2026-12-21), and one
    // the document turns is turned once (1001.1015, cond-mat0411138). `convert` takes what Ghostscript fails on, and a
    // `page=` (its `[N]`).
    if Self::is_postscript(source)
      && page.is_none()
      && Self::convert_eps_via_gs(source, dest, density, window)
    {
      return true;
    }
    if window.is_some() {
      return false;
    }
    // For PDF sources, try fast subprocess rasterizers in measured-
    // speed order. Subprocess (not linked) so library license doesn't
    // propagate — same legal pattern as invoking `git` or `ffmpeg`.
    // In-process Rust crates were evaluated 2026-05-12 and rejected
    // (mupdf-rs AGPL, poppler-rs GPL, pdfium-render single-threaded).
    //
    //   1. mutool (MuPDF CLI) — ~1.7× faster than pdftocairo on the canvas slow-tail
    //      (matplotlib/pgfplots scatter PDFs).
    //   2. pdftocairo (poppler) — universally available with TeX Live; 25× faster than convert/gs.
    //   3. gs — where neither could be started; a PDF they refuse goes on to `convert`.
    //   4. convert/gs — last-resort, hard-timeout-bounded.
    if Self::should_try_pdf_cairo_path(source) && dest.to_lowercase().ends_with(".png") {
      let mut installed = false;
      for convert in [
        Self::convert_pdf_via_mutool,
        Self::convert_pdf_via_pdftocairo,
      ] {
        match convert(source, dest, density, page) {
          Ok(()) => return true,
          Err(why) => installed |= why == NoImage::Failed,
        }
      }
      if !installed && Self::convert_pdf_via_gs(source, dest, density, page) {
        return true;
      }
    }
    // Shell out to convert (matching Perl's approach); -define pdf:use-cropbox=true matches Perl's Image::Magick
    // option (line 466).
    // Wall-clock timeout to bound `gs`-via-`convert` runaways on
    // pathological PDFs (raster-heavy or with broken xref tables).
    // Matches the vector-SVG path's defensive bound; without this, an
    // arbitrary `convert` invocation could run for minutes and stall
    // the entire post-processing phase. 60 s is enough for any
    // reasonably-sized graphic; tune via `LATEXML_CONVERT_TIMEOUT_SECS`.
    //
    // Crucially: `run_with_timeout` puts convert in its own process
    // group via setsid+pre_exec (Unix), so killing convert on timeout
    // also kills the gs grandchild. Without that, gs orphaned by a
    // dying convert kept running 10+ min and stalled the sandbox.
    let mut cmd = std::process::Command::new(im_convert_program());
    cmd
      .arg("-define")
      .arg("pdf:use-cropbox=true")
      .arg("-density")
      .arg(density.to_string())
      .arg(&source_arg)
      .arg(dest);
    let timeout = std::time::Duration::from_secs(Self::convert_timeout_secs());
    let start = std::time::Instant::now();
    match Self::run_with_timeout(cmd, timeout) {
      Ok(status) => {
        // A clean exit is NOT sufficient: ImageMagick `convert` (and the `gs`
        // it drives) exits 0 on some corrupt/unrenderable inputs while writing
        // no file. Require an actual non-empty output so a genuine "no image"
        // failure surfaces (returns false → the caller's imageprocessing
        // Error) instead of being mistaken for success and emitting a
        // broken/empty <img>. The fast PDF/EPS paths already verify their
        // output (mutool/pdftocairo check `dest.exists()`); this brings the
        // final `convert` fallback in line.
        if status.success() && Self::produced_output(dest) {
          true
        } else {
          let _ = std::fs::remove_file(dest); // drop any partial/empty output
          false
        }
      },
      Err(_) => {
        // (one that is not installed did not run at all: the caller's Error names it)
        if start.elapsed() >= timeout {
          Warn!(
            "shell",
            "convert",
            "Graphics: convert/gs for {} exceeded {} s — killed",
            source,
            timeout.as_secs()
          );
        }
        let _ = std::fs::remove_file(dest);
        false
      },
    }
  }

  /// True iff `dest` was actually written as a usable (non-empty) file. Used to
  /// validate a subprocess conversion whose exit code alone is unreliable
  /// (`convert`/`gs` can exit 0 having produced nothing). A 0-byte file counts
  /// as failure — it would render as a broken image.
  fn produced_output(dest: &str) -> bool {
    std::fs::metadata(dest)
      .map(|m| m.len() > 0)
      .unwrap_or(false)
  }

  /// Hard timeout (seconds) for the `convert` subprocess. Mirrors
  /// `svg_convert_timeout_secs`; default 60 s. Override via
  /// `LATEXML_CONVERT_TIMEOUT_SECS` for debugging.
  fn convert_timeout_secs() -> u64 { CONVERT_TIMEOUT_SECS.unwrap_or(60) }
}

/// An element of an SVG text, as [`svg_elements`] reads it: its name, its start tag (up to the
/// `>`) and its child elements.
struct SvgElement<'a> {
  name:     &'a str,
  tag:      &'a str,
  children: Vec<usize>,
}

/// The elements of an SVG text in document order (the root first), skipping comments,
/// processing instructions, CDATA and the DOCTYPE; `None` when the tags do not nest.
fn svg_elements(text: &str) -> Option<Vec<SvgElement<'_>>> {
  let mut elements: Vec<SvgElement> = Vec::new();
  let mut open: Vec<usize> = Vec::new();
  let mut at = 0;
  while let Some(offset) = text[at..].find('<') {
    let start = at + offset;
    let rest = &text[start..];
    let skip = [
      ("<!--", "-->"),
      ("<![CDATA[", "]]>"),
      ("<?", "?>"),
      ("<!", ">"),
    ]
    .iter()
    .find(|(opener, _)| rest.starts_with(opener));
    if let Some((_, closer)) = skip {
      at = start + rest.find(closer)? + closer.len();
      continue;
    }
    let tag = latexml_core::util::image::xml_start_tag(rest)?;
    at = start + tag.len() + 1;
    if let Some(name) = tag.strip_prefix("</") {
      let top = open.pop()?;
      if elements[top].name != name.trim() {
        return None;
      }
      continue;
    }
    let name = tag[1..]
      .split(|c: char| c.is_whitespace() || c == '/')
      .next()
      .unwrap_or_default();
    let index = elements.len();
    if let Some(&parent) = open.last() {
      elements[parent].children.push(index);
    }
    elements.push(SvgElement {
      name,
      tag,
      children: Vec::new(),
    });
    if !tag.ends_with('/') {
      open.push(index);
    }
  }
  open.is_empty().then_some(elements)
}

/// The linear part `[a, b, c, d]` of an SVG transform (a `matrix(a b c d e f)`); `None` for a
/// function it does not read.
fn svg_transform_linear(list: &str) -> Option<[f64; 4]> {
  let mut m = [1.0, 0.0, 0.0, 1.0];
  let mut rest = list.trim();
  while !rest.is_empty() {
    let (name, tail) = rest.split_once('(')?;
    let (args, tail) = tail.split_once(')')?;
    let args: Vec<f64> = args
      .split(|c: char| c.is_whitespace() || c == ',')
      .filter(|v| !v.is_empty())
      .map(str::parse)
      .collect::<Result<_, _>>()
      .ok()?;
    let f = match (name.trim(), args.as_slice()) {
      ("matrix", [a, b, c, d, _, _]) => [*a, *b, *c, *d],
      ("translate", [_] | [_, _]) => [1.0, 0.0, 0.0, 1.0],
      ("scale", [s]) => [*s, 0.0, 0.0, *s],
      ("scale", [sx, sy]) => [*sx, 0.0, 0.0, *sy],
      ("rotate", [deg, ..]) => {
        let (sin, cos) = deg.to_radians().sin_cos();
        [cos, sin, -sin, cos]
      },
      _ => return None,
    };
    m = linear_compose(m, f);
    rest = tail.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
  }
  Some(m)
}

/// `m` then `f`, as SVG nests transforms (`[a, b, c, d]`, the columns of the linear part).
fn linear_compose(m: [f64; 4], f: [f64; 4]) -> [f64; 4] {
  [
    m[0] * f[0] + m[2] * f[1],
    m[1] * f[0] + m[3] * f[1],
    m[0] * f[2] + m[2] * f[3],
    m[1] * f[2] + m[3] * f[3],
  ]
}

/// A raster an SVG render draws larger than its own pixels: its size in pixels and its largest
/// scale in user units (the PDF's bp, as mutool and pdftocairo keep them) per pixel; `None`
/// where unreadable.
#[derive(Debug, PartialEq)]
struct EnlargedRaster {
  pixels: Option<(usize, usize)>,
  scale:  Option<f64>,
}

/// The first `<image>` in `text` drawn larger than its pixels (beyond float noise, 1 %) on any
/// placement, directly or through `<use>` (pdftocairo). An image whose size, pixels or
/// placement it cannot read (a `<pattern>`, a `<symbol>`, a skew) counts as enlarged.
fn svg_enlarged_raster(text: &str) -> Option<EnlargedRaster> {
  use latexml_core::util::image::svg_attr_value;
  const TOLERANCE: f64 = 1.01;
  fn href(tag: &str) -> Option<&str> {
    svg_attr_value(tag, "xlink:href").or_else(|| svg_attr_value(tag, "href"))
  }
  fn pixels(tag: &str) -> Option<(usize, usize)> { href(tag).and_then(data_uri_pixels) }
  /// User units per pixel along the image's wider-drawn axis, under the linear map `m`.
  fn scale(tag: &str, m: [f64; 4]) -> Option<f64> {
    let length = |name| svg_attr_value(tag, name).and_then(|v| v.trim().parse::<f64>().ok());
    let (w, h, (pw, ph)) = (length("width")?, length("height")?, pixels(tag)?);
    let sx = w * m[0].hypot(m[1]) / pw as f64;
    let sy = h * m[2].hypot(m[3]) / ph as f64;
    Some(sx.max(sy)).filter(|s| s.is_finite())
  }
  struct Walk<'a> {
    elements: &'a [SvgElement<'a>],
    ids:      HashMap<&'a str, usize>,
    /// Each reached image's largest scale; `None` once a placement is unreadable.
    scales:   HashMap<usize, Option<f64>>,
  }
  impl Walk<'_> {
    fn element(&mut self, at: usize, m: Option<[f64; 4]>, depth: usize) {
      let elements = self.elements;
      let e = &elements[at];
      let own =
        svg_attr_value(e.tag, "transform").map_or(Some([1.0, 0.0, 0.0, 1.0]), svg_transform_linear);
      let m = m.zip(own).map(|(m, f)| linear_compose(m, f));
      // A nested `<svg>` scales by its own viewBox, which this does not read.
      let m =
        m.filter(|_| at == 0 || e.name != "svg" || svg_attr_value(e.tag, "viewBox").is_none());
      // A soft mask's image (both tools) is drawn in the masked element's user space.
      let mask = svg_attr_value(e.tag, "mask")
        .and_then(|v| v.trim().strip_prefix("url(#")?.strip_suffix(')'))
        .and_then(|id| self.ids.get(id).copied())
        .filter(|&target| elements[target].name == "mask" && depth < 8);
      if let Some(target) = mask {
        let units = svg_attr_value(elements[target].tag, "maskContentUnits");
        let m = m.filter(|_| units.is_none_or(|u| u.trim() == "userSpaceOnUse"));
        for &child in &elements[target].children {
          self.element(child, m, depth + 1);
        }
      }
      match e.name {
        "image" => {
          let s = m.and_then(|m| scale(e.tag, m));
          let worst = self.scales.entry(at).or_insert(s);
          *worst = worst.zip(s).map(|(a, b)| a.max(b));
        },
        "use" if depth < 8 => {
          if let Some(&target) = href(e.tag).and_then(|h| self.ids.get(h.trim_start_matches('#'))) {
            // A `<symbol>` scales by its own viewBox, which this does not read.
            let m = m.filter(|_| elements[target].name != "symbol");
            self.element(target, m, depth + 1);
          }
        },
        _ => {
          for &child in &e.children {
            if !matches!(
              elements[child].name,
              "defs" | "clipPath" | "mask" | "pattern" | "symbol" | "marker"
            ) {
              self.element(child, m, depth);
            }
          }
        },
      }
    }
  }
  if !text.contains("<image") {
    return None;
  }
  let Some(elements) = svg_elements(text) else {
    return Some(EnlargedRaster { pixels: None, scale: None });
  };
  let ids = elements
    .iter()
    .enumerate()
    .filter_map(|(i, e)| Some((svg_attr_value(e.tag, "id")?, i)))
    .collect();
  let mut walk = Walk {
    elements: &elements,
    ids,
    scales: HashMap::default(),
  };
  if !elements.is_empty() {
    walk.element(0, Some([1.0, 0.0, 0.0, 1.0]), 0);
  }
  // An image the walk never reached is drawn some way it does not read. A 1×1 raster is never enlarged, however it
  // is drawn: a browser cannot blur a single pixel (DG 2026-11-14; 1503.05958's figures carry several).
  elements.iter().enumerate().find_map(|(i, e)| {
    let scale = walk.scales.get(&i).copied().flatten();
    let single_pixel = pixels(e.tag) == Some((1, 1));
    (e.name == "image" && !single_pixel && scale.is_none_or(|s| s > TOLERANCE))
      .then(|| EnlargedRaster { pixels: pixels(e.tag), scale })
  })
}

/// The pixel size of a base64 `data:` URI's image, from its header.
fn data_uri_pixels(uri: &str) -> Option<(usize, usize)> {
  let (meta, data) = uri.strip_prefix("data:")?.split_once(',')?;
  if !meta.ends_with(";base64") {
    return None;
  }
  // A PNG names its size in the first bytes; a JPEG's frame header may sit past its metadata.
  [4096, usize::MAX].into_iter().find_map(|limit| {
    let size = imagesize::blob_size(&base64_prefix(data, limit)).ok()?;
    Some((size.width, size.height))
  })
}

/// Whether a base64 `data:image/jpeg` URI in `text` holds a 4-component (CMYK or YCCK) JPEG: browsers read
/// one as Adobe-inverted CMYK and paint mutool's plain CMYK near black (1611.08097, ar5iv issue 361).
fn svg_has_cmyk_jpeg(text: &str) -> bool {
  text.match_indices("data:").any(|(at, _)| {
    let Some((meta, data)) = text[at + "data:".len()..].split_once(',') else {
      return false;
    };
    // A JPEG's frame header may sit past its metadata, as in `data_uri_pixels`.
    meta
      .strip_suffix(";base64")
      .is_some_and(|mime| mime.eq_ignore_ascii_case("image/jpeg"))
      && [4096, usize::MAX]
        .into_iter()
        .find_map(|limit| jpeg_components(&base64_prefix(data, limit)))
        == Some(4)
  })
}

/// The component count of a JPEG's first frame header (SOFn), reached by walking the marker segments
/// (ITU T.81 B.1.1: `0xFF` fill bytes, standalone `RSTn`/`TEM`, every other segment length-prefixed);
/// `None` where `bytes` ends or the scan starts first.
fn jpeg_components(bytes: &[u8]) -> Option<u8> {
  if bytes.get(..2)? != [0xFF, 0xD8] {
    return None;
  }
  let mut at = 2;
  loop {
    if *bytes.get(at)? != 0xFF {
      return None;
    }
    while *bytes.get(at)? == 0xFF {
      at += 1;
    }
    let marker = bytes[at];
    at += 1;
    match marker {
      // SOF0-SOF15 but DHT (C4), JPG (C8) and DAC (CC): length, precision, height, width, Nf.
      0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => return bytes.get(at + 7).copied(),
      0x01 | 0xD0..=0xD7 => {},
      0x00 | 0xD8..=0xDA => return None,
      _ => {
        let length = usize::from(u16::from_be_bytes([*bytes.get(at)?, *bytes.get(at + 1)?]));
        if length < 2 {
          return None;
        }
        at += length;
      },
    }
  }
}

/// Decode base64 `data` (whitespace skipped) up to `limit` bytes.
fn base64_prefix(data: &str, limit: usize) -> Vec<u8> {
  let mut out = Vec::new();
  let (mut acc, mut bits) = (0u32, 0u32);
  for c in data.bytes() {
    let v = match c {
      b'A'..=b'Z' => c - b'A',
      b'a'..=b'z' => c - b'a' + 26,
      b'0'..=b'9' => c - b'0' + 52,
      b'+' => 62,
      b'/' => 63,
      _ if c.is_ascii_whitespace() => continue,
      _ => break,
    };
    acc = (acc << 6 | u32::from(v)) & 0xffff;
    bits += 6;
    if bits >= 8 {
      bits -= 8;
      out.push((acc >> bits) as u8);
      if out.len() >= limit {
        break;
      }
    }
  }
  out
}

/// The content digests of the files one naming call reads, each read once.
#[derive(Default)]
struct Digests(std::cell::RefCell<HashMap<PathBuf, Option<crate::graphics_cache::SourceDigest>>>);

impl Digests {
  /// The digest of the file at `path` (`None`: unreadable).
  fn of(&self, path: &Path) -> Option<crate::graphics_cache::SourceDigest> {
    self
      .0
      .borrow_mut()
      .entry(path.to_path_buf())
      .or_insert_with(|| crate::graphics_cache::SourceDigest::of_file(path))
      .clone()
  }

  /// The file's content digest.
  fn content(&self, path: &Path) -> Option<[u8; 32]> { self.of(path).map(|d| d.content()) }
}

fn hex(digest: &[u8; 32]) -> String { digest.iter().map(|b| format!("{b:02x}")).collect() }

/// Map a destination path to a `&'static str` extension suitable for
/// `graphics_cache::RenderKey::ext`. Only common image targets need to
/// round-trip through the cache; anything else collapses to `""` and
/// still keys correctly (the cache file simply lacks an extension).
fn ext_from_path(path: &str) -> &'static str {
  let lower = path.rsplit('/').next().unwrap_or(path);
  if let Some(idx) = lower.rfind('.') {
    let tail = &lower[idx + 1..];
    if tail.eq_ignore_ascii_case("png") {
      "png"
    } else if tail.eq_ignore_ascii_case("svg") {
      "svg"
    } else if tail.eq_ignore_ascii_case("jpg") || tail.eq_ignore_ascii_case("jpeg") {
      "jpg"
    } else if tail.eq_ignore_ascii_case("gif") {
      "gif"
    } else if tail.eq_ignore_ascii_case("webp") {
      "webp"
    } else {
      ""
    }
  } else {
    ""
  }
}

impl Processor for Graphics {
  fn get_name(&self) -> &str { &self.name }

  fn resource_prefix(&self) -> Option<&str> { self.names.prefix.as_deref() }

  fn to_process(&self, doc: &PostDocument) -> Vec<Node> {
    doc.findnodes("//ltx:graphics[not(@imagesrc)]")
  }

  fn process(&mut self, doc: PostDocument, nodes: Vec<Node>) -> ProcessResult {
    let dirs = self.page_dirs(&doc);
    let dest_dir = dirs.dest_dir.clone();
    let source_dir = dirs.source_dir.clone();
    let effective_dpi = self.effective_dpi(&doc);
    let n_to_process = nodes.len();
    latexml_core::telemetry::set_graphics_assets(n_to_process as u32);

    // The run's resource names, handed back below: every page allocates from one sequence (issue 995).
    let mut names = std::mem::take(&mut self.names);

    // Two-phase plan so the slow per-image `convert` subprocess and
    // `read_image_dimensions` calls can run in parallel without touching
    // the libxml DOM off-thread.
    //
    // Phase 1 (serial, `plan_page`): read each node's attributes, resolve source path,
    // decide the conversion kind, and allocate resource names.
    //   - `Plan::NotFound` — apply fallback on the main thread later
    //   - `Plan::Copy { .. }` — apply on the main thread later (cheap)
    //   - `Plan::Convert { .. }` — independent; run in parallel.
    // Phase 2 (parallel): run convert_image + read_image_dimensions for
    // `Plan::Convert` entries. Produces `JobResult`s keyed by node index.
    // Phase 3 (serial): apply DOM mutations on the main thread in original
    // node order so attribute writes happen on the libxml-owning thread.
    let PagePlan {
      plans,
      jobs: convert_jobs,
      known,
    } = self.plan_page(&doc, &nodes, &dirs, &mut names, effective_dpi);

    // Phase 2: parallel conversions. Bounded worker count to avoid
    // oversubscribing when many images are in flight. `convert` itself
    // is single-threaded per invocation, so the ceiling is useful CPU
    // parallelism — capped at a reasonable limit to avoid fork/memory
    // storms with many-image papers.
    let convert_count = convert_jobs.len();
    for job in &convert_jobs {
      if let Some(parent) = Path::new(&job.abs_dest_str).parent() {
        std::fs::create_dir_all(parent).ok();
      }
    }
    // Worker cap controls fork-fan-out of mutool / pdftocairo / convert.
    // Each spawn pulls libgs + libpoppler + libpng into a fresh
    // address space (~30 ms ambient), so on graphics-heavy papers
    // (e.g. LHCb 2402.01336 with 17 unique PDFs) sub-batches at
    // cap = 8 added wasted batch boundaries on a 28-CPU host. 22 is
    // a measured sweet spot on 28-core machines under the canvas
    // sweep workload: high enough to one-shot the typical tail-
    // paper graphics fan, low enough to leave headroom for the
    // outer cortex_worker pool (12-16 workers) without the kernel
    // scheduler thrashing — 12 × 32 ≈ 384 inflight subprocs trips
    // the internal 60 s watchdog and produces the "sweep flake"
    // pattern in stages 2/4/5. 12 × 22 ≈ 264 stays under the
    // measured starvation threshold. The 1910.01256 mini-bench
    // (5 PDFs) is unaffected because it is already <= cap.
    let worker_cap = std::thread::available_parallelism()
      .map(|n| n.get())
      .unwrap_or(4)
      .clamp(1, 22);
    let n_workers = convert_count.min(worker_cap).max(1);
    let mut outcomes: Vec<ConvertOutcome> = Vec::with_capacity(convert_count);
    if convert_count > 0 {
      use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
      let next = AtomicUsize::new(0);
      // Subprocess tally: telemetry's thread_local! STATE is per-thread,
      // and worker threads exit before `phase_us[graphics]` aggregation,
      // so worker increments would be lost. Accumulate in a shared
      // AtomicU32 here and merge into telemetry once the scope joins.
      // One increment per `Self::convert_image_svg` / `Self::convert_image`
      // call (the EPS-via-PDF internal pair counts as one).
      let subproc_count = AtomicU32::new(0);
      let subproc_ref = &subproc_count;
      // Copy out of `self` before the scope: the worker closures must not
      // borrow `self` (it is `&mut` here), and `CachePolicy` is `Copy`.
      let cache_policy = self.cache_policy;
      // Unique conversion jobs only. Repeated nodes with the same
      // source/page/options share one subprocess result, while distinct
      // options keep separate outputs.
      let jobs: Vec<&ConvertJob> = convert_jobs.iter().collect();
      // Each worker accumulates into a thread-local Vec returned from
      // its closure; the main thread merges them after scope join. No
      // shared mutable state during the parallel phase — replaces the
      // previous `Mutex<Vec<…>>` per project policy (thread_local-only
      // for in-memory state, no `Mutex`).
      // R35.C: spawn workers with a small (2 MB) stack via
      // `spawn_scoped`, which returns Result; if a spawn fails with
      // EAGAIN/WouldBlock (canvas + 6 GB ulimit can run out of address
      // space on graphics-heavy papers — witness hep-ph0012156, 12778
      // formulas, R35.C), drop the failure and let the surviving
      // workers pick up the remaining jobs via the shared `next`
      // counter. If every spawn fails, run all jobs on the current
      // thread instead of crashing.
      type WorkerResult = (
        Vec<ConvertOutcome>,
        latexml_core::util::logger::CapturedDiagnostics,
      );
      let worker_outcomes: Vec<WorkerResult> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..n_workers)
          .filter_map(|_| {
            std::thread::Builder::new()
              .stack_size(2 * 1024 * 1024)
              .spawn_scoped(s, || {
                // Capture this worker's diagnostics and hand them back on join.
                // LOG_BUFFER + REPORT are per-thread, so an Error!/Warn! a
                // conversion raises on this worker would otherwise be lost from
                // cortex.log AND from status_code. The main thread replays them
                // (text + count deltas) in worker order after the scope joins.
                latexml_core::util::logger::capture(|| {
                  let mut local = Vec::<ConvertOutcome>::new();
                  loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= jobs.len() {
                      break;
                    }
                    let ConvertJob {
                      job_id,
                      source,
                      stand_ins,
                      digest,
                      page,
                      rel_dest,
                      abs_dest_str,
                      svg_paths,
                      vector,
                      copy_source,
                      ops,
                      window,
                      density,
                      ppi,
                      sizing,
                      dpi,
                    } = jobs[i];
                    // Fresh converter-diagnostic slate for this node, so the
                    // failed_to_convert Error (if it fires) reports THIS asset's
                    // converter error, not a previous job's.
                    take_converter_diag();
                    let started = std::time::Instant::now();
                    // Each output is made in a private staged file beside its destination and
                    // installed by one rename (`writer::Staged`): parallel page-render workers
                    // convert a figure their pages share into the same destination, and a worker
                    // that judged or removed a sibling's half-written `fig.svg` switched pages to a
                    // PNG and deleted the file under the rest. The cache layer (graphics_cache)
                    // links a matching cached output into the staged file before any subprocess
                    // fires and round-trips the dimensions through a .dims sidecar; misses fall
                    // through to the real conversion + measure and write back on success. Disable
                    // via LATEXML_GRAPHICS_CACHE_OFF=1.
                    let mut vector_failed = false;
                    let svg_outcome = 'svg: {
                      let Some((rel_svg, abs_svg)) = svg_paths.as_ref().filter(|_| *vector) else {
                        break 'svg None;
                      };
                      let staged = crate::writer::Staged::beside(Path::new(abs_svg));
                      let stage = staged.path().to_string_lossy().into_owned();
                      let svg_key = crate::graphics_cache::RenderKey {
                        page:    *page,
                        density: 0,
                        ext:     "svg",
                        method:  "",
                      };
                      let svg_res = crate::graphics_cache::with_cache_dims(
                        cache_policy,
                        source,
                        digest.as_ref(),
                        &stage,
                        svg_key,
                        || {
                          subproc_ref.fetch_add(1, Ordering::Relaxed);
                          Self::convert_image_svg(source, &stage, *page).into()
                        },
                        || None,
                      );
                      let crate::graphics_cache::ConvertResult::Ok { .. } = svg_res else {
                        vector_failed = true;
                        break 'svg None;
                      };
                      // Judged on this job's own render, past the cache, so a cached render is
                      // too: a raster drawn larger than its pixels takes the PNG path (DG
                      // 2026-11-14, OD #1034).
                      let bytes = match std::fs::read(&stage) {
                        Ok(bytes) => bytes,
                        Err(e) => {
                          Warn!(
                            "shell",
                            "svg",
                            "Graphics: can't read the vector render of {} ({}); using a raster",
                            source,
                            e
                          );
                          break 'svg None;
                        },
                      };
                      // A browser refuses an SVG that is not UTF-8.
                      let Ok(mut text) = String::from_utf8(bytes) else {
                        Warn!(
                          "shell",
                          "svg",
                          "Graphics: the vector render of {} is not UTF-8; using a raster",
                          source
                        );
                        break 'svg None;
                      };
                      if let Some(EnlargedRaster { pixels, scale }) = svg_enlarged_raster(&text) {
                        Info!(
                          "shell",
                          "svg",
                          "Graphics: {} draws a {} raster at {} bp per pixel; using a PNG",
                          source,
                          pixels.map_or("?".to_string(), |(w, h)| format!("{w}x{h}")),
                          scale.map_or("?".to_string(), |s| format!("{s:.2}"))
                        );
                        break 'svg None;
                      }
                      // mutool's render when pdftocairo could not replace it, or one cached before.
                      if svg_has_cmyk_jpeg(&text) {
                        Info!(
                          "shell",
                          "svg",
                          "Graphics: the vector render of {} holds a CMYK JPEG, which browsers \
                           paint inverted; using a PNG",
                          source
                        );
                        break 'svg None;
                      }
                      // The crop and the display size rewrite the root in memory; the file is replaced once, by
                      // rename (`writer::write_atomic`): the staged render may be a hard link to a cache entry.
                      let crop = ops
                        .iter()
                        .find(|op| matches!(op, GraphicxOp::Trim { .. } | GraphicxOp::Clip { .. }));
                      let mut rewritten = false;
                      // (its root's own size, not whole px: `scale=5` made half a px two and a half)
                      let raw_dims = match crop.map(|op| Self::crop_svg(&text, op)) {
                        None | Some(Ok(None)) => latexml_core::util::image::svg_size_px(&text),
                        Some(Ok(Some(cropped))) => {
                          text = cropped;
                          rewritten = true;
                          latexml_core::util::image::svg_size_px(&text)
                        },
                        Some(Err(why)) => {
                          Warn!(
                            "shell",
                            "svg",
                            "Graphics: can't crop the vector render of {} ({}); cropping a \
                             raster instead",
                            source,
                            why
                          );
                          break 'svg None;
                        },
                      };
                      // The display size Plan::Convert gives the object, from the same size and ops.
                      if let Some((rw, rh)) = raw_dims.filter(|_| !sizing.is_empty()) {
                        let (w, h) = Self::apply_graphicx_op_list(rw, rh, SVG_PPI, sizing, *dpi);
                        // graphicx's two scales differ: `xscale`/`yscale`, or a box without `keepaspectratio`.
                        let stretch = sizing.iter().any(|op| match *op {
                          GraphicxOp::Scale { x, y } => x != y,
                          GraphicxOp::ScaleTo { w, h, keep_aspect } => {
                            w.is_some() && h.is_some() && !keep_aspect
                          },
                          _ => false,
                        });
                        match Self::size_svg(&text, w, h, stretch) {
                          Ok(sized) => {
                            text = sized;
                            rewritten = true;
                          },
                          Err(why) => {
                            Warn!(
                              "shell",
                              "svg",
                              "Graphics: can't size the vector render of {} ({}); using a raster",
                              source,
                              why
                            );
                            break 'svg None;
                          },
                        }
                      }
                      if rewritten
                        && let Err(e) =
                          crate::writer::write_atomic(Path::new(&stage), text.as_bytes())
                      {
                        Warn!(
                          "shell",
                          "svg",
                          "Graphics: can't rewrite the vector render of {} ({}); using a raster",
                          source,
                          e
                        );
                        break 'svg None;
                      }
                      drop(text);
                      if let Err(e) = staged.install(Path::new(abs_svg)) {
                        Warn!(
                          "shell",
                          "svg",
                          "Graphics: can't install the vector render of {} as {} ({}); falling \
                           back to raster",
                          source,
                          abs_svg,
                          e
                        );
                        break 'svg None;
                      }
                      Some(ConvertOutcome {
                        job_id: *job_id,
                        imagesrc: Some(rel_svg.clone()),
                        raw_dims,
                        ppi: SVG_PPI,
                      })
                    };
                    // The raster: converted (or, for a web-native raster whose pixels change,
                    // copied) into its staged file, cropped or turned there, then installed —
                    // never over its own source (the resource cache names no file another source claimed).
                    let raster_dims = if svg_outcome.is_some() {
                      None
                    } else {
                      let staged = crate::writer::Staged::beside(Path::new(abs_dest_str));
                      let stage = staged.path().to_string_lossy().into_owned();
                      let windowed = window.and_then(|part| {
                        let [x0, y0, x1, y1] = part;
                        let size = (x1 - x0, y1 - y0);
                        let density = Self::raster_density_for(source, None, Some(size));
                        let raster_key = crate::graphics_cache::RenderKey {
                          page: None,
                          density,
                          ext: ext_from_path(abs_dest_str),
                          method: &Self::window_method(source, &part),
                        };
                        let drawn = crate::graphics_cache::with_cache_dims(
                          cache_policy,
                          source,
                          digest.as_ref(),
                          &stage,
                          raster_key,
                          || {
                            subproc_ref.fetch_add(1, Ordering::Relaxed);
                            Self::convert_image(source, &stage, density, None, Some(part))
                          },
                          || {
                            Self::read_image_dimensions(&stage).map(|(w, h)| {
                              crate::graphics_cache::CachedDims { width: w, height: h }
                            })
                          },
                        );
                        matches!(drawn, crate::graphics_cache::ConvertResult::Ok { .. })
                          .then_some((drawn, density))
                      });
                      // What Ghostscript drew needs no crop, and has its own density.
                      let (ops, ppi) = match &windowed {
                        Some((_, density)) => (
                          &ops
                            .iter()
                            .filter(|op| !latexml_core::util::image::is_crop(op))
                            .cloned()
                            .collect::<Vec<_>>(),
                          (f64::from(*density), f64::from(*density)),
                        ),
                        None => (ops, *ppi),
                      };
                      let raster_res = if let Some((drawn, _)) = windowed {
                        drawn
                      } else if *copy_source {
                        match std::fs::copy(source, &stage)
                          .inspect_err(|e| record_converter_diag(format!("copy {source}: {e}")))
                        {
                          Ok(_) => crate::graphics_cache::ConvertResult::Ok {
                            dims: Self::read_image_dimensions(&stage).map(|(w, h)| {
                              crate::graphics_cache::CachedDims { width: w, height: h }
                            }),
                          },
                          Err(_) => crate::graphics_cache::ConvertResult::Failed,
                        }
                      } else {
                        // Ghostscript failed on the window: `convert` draws the page, to be cropped.
                        let page = page.or(window.map(|_| 1));
                        let raster_key = crate::graphics_cache::RenderKey {
                          page,
                          density: *density,
                          ext: ext_from_path(abs_dest_str),
                          method: Self::raster_method(source),
                        };
                        crate::graphics_cache::with_cache_dims(
                          cache_policy,
                          source,
                          digest.as_ref(),
                          &stage,
                          raster_key,
                          || {
                            subproc_ref.fetch_add(1, Ordering::Relaxed);
                            Self::convert_image(source, &stage, *density, page, None)
                          },
                          || {
                            Self::read_image_dimensions(&stage).map(|(w, h)| {
                              crate::graphics_cache::CachedDims { width: w, height: h }
                            })
                          },
                        )
                      };
                      if let crate::graphics_cache::ConvertResult::Ok { dims } = raster_res {
                        let mut raw_dims = dims.map(|d| (d.width, d.height));
                        if !ops.is_empty() {
                          match Self::transform_raster_inplace(&stage, ops, ppi.0 / 72.0) {
                            Ok(Some(size)) => raw_dims = Some(size),
                            Ok(None) => {},
                            Err(why) => Error!(
                              "imageprocessing",
                              "transform",
                              "Graphics: {}; {} is shown untransformed",
                              why,
                              source
                            ),
                          }
                        }
                        let dest = Path::new(abs_dest_str);
                        let installed = if crate::writer::same_file(Path::new(source), dest) {
                          Err(std::io::Error::other(format!(
                            "{abs_dest_str} is the source itself"
                          )))
                        } else {
                          staged.install(dest)
                        };
                        match installed {
                          Ok(()) => Some((raw_dims, ppi)),
                          Err(e) => {
                            record_converter_diag(format!("install {abs_dest_str}: {e}"));
                            None
                          },
                        }
                      } else {
                        None
                      }
                    };
                    // Said once what is shown is known: a stand-in has its own Warning.
                    let warn_no_vector = || {
                      if vector_failed {
                        Warn!(
                          "shell",
                          "svg",
                          "Graphics: vector-SVG path failed for {}, falling back to raster",
                          source
                        );
                      }
                    };
                    let outcome = if let Some(o) = svg_outcome {
                      o
                    } else if let Some((raw_dims, ppi)) = raster_dims {
                      warn_no_vector();
                      ConvertOutcome {
                        job_id: *job_id,
                        imagesrc: Some(rel_dest.clone()),
                        raw_dims: raw_dims.map(exact),
                        ppi,
                      }
                    } else {
                      // Final-failure: every conversion path exhausted. Mirror
                      // Perl Graphics.pm L324-329 (Error + `return` with NO
                      // imagesrc) — do NOT fall back to copying the raw source.
                      // A raw .eps/.ps/.pdf is never usable on the web; copying it
                      // would emit a broken `<img src="fig.eps">`. Leaving
                      // @imagesrc unset makes the HTML5 XSLT
                      // (LaTeXML-misc-xhtml.xsl L154) render the node as
                      // `class="ltx_missing ltx_missing_image"` (empty src) — the
                      // correct "couldn't render" signal. (User directive
                      // 2026-06-22; raw .eps/.pdf are never web-native.)
                      // Error class/object mirror Perl Graphics.pm:274 so the
                      // harness aggregates with engine/package emissions.
                      // Object is the failure TYPE (not the filename) so the
                      // harness can aggregate by failure mode. The message marks
                      // the SOURCE asset (the input that failed) as the subject —
                      // NOT the target — so the log clearly identifies which
                      // input could not be rendered; the intended target is
                      // secondary context.
                      // Surface the last converter's stderr / spawn error so an
                      // environment failure (gs not installed, AppArmor denial,
                      // ImageMagick policy block) is self-diagnosing in the log.
                      let why = take_converter_diag()
                        .unwrap_or_else(|| "no converter diagnostic captured".to_string());
                      // Another file of the graphic's name shows it (Perl's pick may have been that one).
                      // After a converter that ran out of its time, only one that needs none.
                      let in_time = started.elapsed().as_secs() < Self::convert_timeout_secs();
                      let mut fitting = (stand_ins.iter())
                        .filter(|other| in_time || !other.needs_a_converter(jobs[i]));
                      if let Some((shown, outcome)) = fitting.find_map(|other| {
                        subproc_ref.fetch_add(1, Ordering::Relaxed);
                        Some((&other.source, Self::show_stand_in(jobs[i], other)?))
                      }) {
                        Warn!(
                          "imageprocessing",
                          "failed_to_convert",
                          "Graphics: failed to convert source asset {} ({}); {} is shown in its place",
                          source,
                          why,
                          shown
                        );
                        local.push(outcome);
                        continue;
                      }
                      warn_no_vector();
                      Error!(
                        "imageprocessing",
                        "failed_to_convert",
                        "Graphics: failed to convert source asset {} — every converter \
                         failed, no usable image produced (intended target {}); last \
                         converter error: {}",
                        source,
                        abs_dest_str,
                        why
                      );
                      ConvertOutcome {
                        job_id:   *job_id,
                        imagesrc: None,
                        raw_dims: None,
                        ppi:      *ppi,
                      }
                    };
                    local.push(outcome);
                  }
                  local
                })
              })
              .ok()
          })
          .collect();
        // Note: if EVERY spawn failed (extreme memory pressure), no
        // jobs run and graphics will be missing from the output. That
        // is much less destructive than panicking the whole worker
        // and losing the entire conversion. Surviving workers always
        // race for the same `next` counter, so a single survivor is
        // enough to complete all jobs.
        //
        // The same degradation policy applies to a worker that PANICS
        // mid-run (observed under fleet memory pressure: 15 papers in
        // the 2026-07 full-arXiv run, where join().unwrap() escalated
        // a thread panic into a whole-conversion Fatal). Surface the
        // payload as a conversion Error and keep the survivors'
        // outcomes — a casualty's unfinished job stays unconverted
        // (the outcomes_by_job lookups below tolerate missing ids).
        handles
          .into_iter()
          .filter_map(|h| match h.join() {
            Ok(res) => Some(res),
            Err(payload) => {
              let msg = payload
                .downcast_ref::<&'static str>()
                .map(|s| (*s).to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "opaque panic payload".to_string());
              Error!(
                "imageprocessing",
                "worker_panicked",
                "Graphics: a conversion worker thread panicked ({}); its \
                 unfinished jobs are skipped and their graphics left \
                 unconverted",
                msg
              );
              None
            },
          })
          .collect()
      });
      // Merge each worker's outcomes AND replay its captured diagnostics on the
      // main thread (in worker order), so any conversion Error!/Warn! reaches the
      // bound cortex.log and registers in the main REPORT / status_code.
      for (v, diags) in worker_outcomes {
        outcomes.extend(v);
        latexml_core::util::logger::replay_captured(diags);
      }
      outcomes.sort_by_key(|o| o.job_id);
      latexml_core::telemetry::add_graphics_subprocess(subproc_count.load(Ordering::Relaxed));
    }
    // A converted image every later page reuses (Perl's `cacheStore`, `Post/Graphics.pm` L331); a failed one is
    // tried again, as Perl's is.
    for outcome in outcomes.iter().filter(|o| o.imagesrc.is_some()) {
      if let Some(job) = convert_jobs.iter().find(|job| job.job_id == outcome.job_id)
        && let Some(entry) = names
          .converted
          .get_mut(&(dest_dir.clone(), job.rel_dest.clone()))
      {
        entry.1 = Some(outcome.clone());
      }
    }
    let outcomes_by_job: HashMap<usize, ConvertOutcome> = outcomes
      .into_iter()
      .chain(known)
      .map(|o| (o.job_id, o))
      .collect();

    // Phase 3: serial DOM mutations. Preserves original node order.
    for plan in &plans {
      match plan {
        Plan::NotFound { idx: _, graphic } => {
          // Perl `Post/Graphics.pm:216-219`: Warn + `return` WITHOUT setting
          // @imagesrc. An earlier Rust-only promotion to Error (2026-05-08)
          // was reverted once the missing `doc.get_search_paths()` half of
          // `find_graphics_paths` was fixed; with sources findable this branch
          // hits only when the .tex references a genuinely non-existent file.
          // We must NOT then set `imagesrc` to the raw `graphic` path: that
          // emits a broken `<img src="missing.eps">` (and leaks a raw
          // .eps/.pdf to the web). Leaving @imagesrc unset makes the HTML5
          // XSLT (LaTeXML-misc-xhtml.xsl L154) render the node as
          // `class="ltx_missing ltx_missing_image"` (empty src) — the correct
          // "couldn't render" signal, matching Perl (user directive
          // 2026-06-22; raw .eps/.pdf are never web-native).
          Warn!(
            "expected",
            "source",
            "No graphic source found; skipping (source was '{}')",
            graphic
          );
        },
        Plan::Copy {
          idx,
          source,
          options,
          rel,
          copy,
        } => {
          let mut node_mut = nodes[*idx].clone();
          let mut rel = rel.clone();
          if *copy && Self::copy_file(source, &dest_dir, &rel).is_none() {
            // If the copy itself failed, still emit a RELATIVE URL (abs2rel),
            // never the raw absolute source path (issue #698 class).
            let planned = std::mem::replace(
              &mut rel,
              latexml_core::util::pathname::relative(source, &source_dir),
            );
            names
              .copies
              .insert((dest_dir.clone(), planned), rel.clone());
          }
          let raw_dims = Self::read_source_dimensions(source);
          let ppi = if ext_from_path(source).eq_ignore_ascii_case("svg") {
            SVG_PPI
          } else {
            Self::raster_ppi(source)
          };
          // Plan::Copy fires for web-native sources whose pixels stay as they
          // are: a raster to crop or turn took Plan::Convert above, so any trim
          // left here crops nothing (`trim=0 0 0 0`). A non-raster source keeps Perl's refusal
          // (`Post/Graphics.pm` L264-271): it warns `limitation` and keeps only
          // the scaling (`image_graphicx_trivialize`, `Util/Image.pm`
          // L290-292). Handing an SVG to `convert` would write a raster under
          // the `.svg` name.
          let is_raster = self
            .type_properties
            .get(ext_from_path(source))
            .and_then(|p| p.raster)
            .unwrap_or(true);
          let all_ops = latexml_core::util::image::parse_graphicx_options(options);
          let ops: Vec<GraphicxOp> = if is_raster {
            all_ops
              .into_iter()
              .filter(|op| !matches!(op, GraphicxOp::Trim { .. } | GraphicxOp::Clip { .. }))
              .collect()
          } else {
            let refused: Vec<String> = all_ops
              .iter()
              .filter_map(|op| match op {
                GraphicxOp::Rotate(a) if a.abs() > 0.5 => Some(format!("angle={a}")),
                GraphicxOp::Trim { .. } => Some("trim".to_string()),
                GraphicxOp::Clip { .. } => Some("viewport".to_string()),
                _ => None,
              })
              .collect();
            if !refused.is_empty() {
              Warn!(
                "limitation",
                "graphics",
                "Cannot (yet) apply complex transforms to non-raster images: dropping {} for {}",
                refused.join(", "),
                source
              );
            }
            all_ops
              .into_iter()
              .filter(|op| matches!(op, GraphicxOp::Scale { .. } | GraphicxOp::ScaleTo { .. }))
              .collect()
          };
          if raw_dims.is_none() {
            // Perl Graphics.pm L310-312 (triv_scaling, image module present
            // but size unusable): warn rather than silently omitting.
            Warn!(
              "expected",
              "image",
              "Couldn't get usable image size for {}",
              source
            );
          }
          let (w, h) = match raw_dims {
            Some((rw, rh)) => {
              let (tw, th) =
                Self::apply_graphicx_op_list(rw.into(), rh.into(), ppi, &ops, effective_dpi);
              (Some(tw), Some(th))
            },
            None => (None, None),
          };
          Self::set_graphic_src(&mut node_mut, &rel, w, h);
        },
        Plan::Convert { idx, options, job_id } => {
          if let Some(out) = outcomes_by_job.get(job_id) {
            let mut node_mut = nodes[*idx].clone();
            if let Some(imagesrc) = &out.imagesrc {
              // The worker cropped and turned the pixels once per job
              // (`transform_raster_inplace`, `crop_svg`); `raw_dims` is
              // the cropped size before the turn, so the display size applies
              // every op but the crop, in key order. A trim that crops nothing
              // (the whole image) sizes nothing either.
              let ops: Vec<GraphicxOp> = latexml_core::util::image::parse_graphicx_options(options)
                .into_iter()
                .filter(|op| !matches!(op, GraphicxOp::Trim { .. } | GraphicxOp::Clip { .. }))
                .collect();
              let (w, h) = match out.raw_dims {
                Some((rw, rh)) => {
                  let (tw, th) = Self::apply_graphicx_op_list(rw, rh, out.ppi, &ops, effective_dpi);
                  (Some(tw), Some(th))
                },
                None => (None, None),
              };
              Self::set_graphic_src(&mut node_mut, imagesrc, w, h);
            }
          }
        },
      }
    }

    Info!(
      "graphics",
      "process",
      "Graphics {} {} to process",
      doc.get_destination().unwrap_or("?"),
      n_to_process
    );
    self.names = names;
    Ok(vec![doc])
  }
}

/// A named parameter of the document's processing instructions: a direct one (`<?latexml DPI="100"?>`) or a latexml.sty
/// package option (`<?latexml package="latexml" options="magnify=1.2"?>`). Port of Perl's `Graphics::getParameter`.
pub(crate) fn document_parameter(doc: &PostDocument, param: &str) -> Option<f64> {
  let direct_re = regex::Regex::new(&format!(
    r#"^\s*{}\s*=\s*[\"']?([\d.]+)[\"']?\s*$"#,
    regex::escape(param)
  ))
  .ok()?;
  let options_re =
    regex::Regex::new(r#"package\s*=\s*[\"']latexml[\"'].*options\s*=\s*[\"'](.*?)[\"']"#).ok()?;
  let param_in_options_re =
    regex::Regex::new(&format!(r#"\b{}\s*=\s*([\d.]+)"#, regex::escape(param))).ok()?;

  for pi in doc.findnodes("//processing-instruction('latexml')") {
    let text = pi.get_content();
    if let Some(cap) = direct_re.captures(&text) {
      return cap[1].parse().ok();
    }
    if let Some(cap) = options_re.captures(&text) {
      if let Some(inner) = param_in_options_re.captures(&cap[1]) {
        return inner[1].parse().ok();
      }
    }
  }
  None
}

#[cfg(test)]
mod tests {
  use super::{postscript::read_postscript_bounding_box_full, *};
  // `EnvGuard` (env mutation, serialised + restored) and `TempDir` (unique
  // name, removed on drop including on panic) are shared with
  // `graphics_cache::tests`; see that module for the rationale. `EnvGuard` is
  // used by the `#[cfg(unix)]` density test and by the platform-independent
  // raster crop test, so its import is ungated (the Windows `cargo check`).
  use crate::test_env::EnvGuard;
  use crate::test_env::TempDir;

  /// A figure whose full path reaches MAX_PATH is converted from an alias the converters can open: shorter, not in the
  /// figure's directory (the user's project), the same bytes, gone when dropped. A short path takes none.
  #[cfg(windows)]
  #[test]
  fn a_figure_path_past_max_path_is_reached_through_a_short_alias() {
    let tmp = TempDir::new("reachable-source");
    let dir = tmp.path().join("d".repeat(120)).join("e".repeat(120));
    std::fs::create_dir_all(&dir).unwrap();
    let figure = dir.join("figure.pdf");
    std::fs::write(&figure, b"%PDF-1.4 figure").unwrap();
    let source = std::path::absolute(&figure).unwrap();
    assert!(source.as_os_str().len() >= 260, "{}", source.display());
    let alias = Graphics::reachable_source(source.to_str().unwrap()).expect("an alias");
    let path = alias.path().to_path_buf();
    assert!(path.as_os_str().len() < 260, "{}", path.display());
    assert_ne!(path.parent(), Some(dir.as_path()));
    assert_eq!(std::fs::read(&path).unwrap(), b"%PDF-1.4 figure");
    drop(alias);
    assert!(!path.exists(), "the alias outlived its drop");
    let short = tmp.path().join("figure.pdf");
    std::fs::write(&short, b"%PDF-1.4").unwrap();
    assert!(Graphics::reachable_source(short.to_str().unwrap()).is_none());
  }

  /// A source file named like an option or an ImageMagick pipe (`-o.pdf`, `|x.pdf`, `png:c.pdf`) reaches the converters
  /// led by `./` (head 427e6ac8095 handed mutool `-o.pdf`, an option); a name already led by a directory is kept.
  #[test]
  fn a_relative_source_reaches_the_converters_as_a_file() {
    let dot = |name: &str| Path::new(".").join(name).to_string_lossy().into_owned();
    for name in ["-o.pdf", "|x.pdf", "png:c.pdf", "fig.eps", "a>b/x.pdf"] {
      assert_eq!(Graphics::file_arg(name), dot(name), "{name}");
    }
    let absolute = std::env::temp_dir().join("-o.pdf");
    for name in ["./-o.pdf", "../|x.pdf", absolute.to_str().unwrap()] {
      assert_eq!(Graphics::file_arg(name), name, "{name}");
    }
  }

  /// A conversion request for `source` to `ext` (no page, no transform: its stem is proposed).
  fn stem_request(source: &str, ext: &str) -> Request {
    let stem = Path::new(source)
      .file_stem()
      .unwrap()
      .to_string_lossy()
      .into_owned();
    Request {
      key:      format!("LaTeXML::Post::Graphics:{source}.{ext}||{source}"),
      bytes:    format!("{ext}|{source}||"),
      owner:    format!("{ext}|||{source}"),
      source:   source.to_string(),
      identity: source.to_string(),
      proposal: Proposal::Stem(stem),
      ext:      ext.to_string(),
      svg_alt:  false,
      copy:     false,
      output:   Output::Render(None),
    }
  }

  fn dests_of(requests: Vec<Request>) -> Vec<String> {
    let pages = [requests];
    let checks = crate::resource_cache::Checks {
      prefix:  "x",
      usable:  &|_| true,
      vouch:   &|_, _, _| true,
      on_disk: None,
      cache:   crate::document::CACHE_FILE,
      warn:    &|_| {},
    };
    DocCache::new(true)
      .with_store(None, |store| {
        store.immediate(|tx, _| crate::resource_cache::resolve(tx, &checks, &pages))
      })
      .unwrap()[0]
      .iter()
      .map(|r| r.name.dest.clone())
      .collect()
  }

  /// #6922: two DIFFERENT sources that share a basename must map to DISTINCT
  /// converted-output files. Before the fix, the first job of each source used
  /// its `file_stem()`, so `figs/a/plot.pdf` and `figs/b/plot.pdf` both became
  /// `plot.png` and the first write won — one figure silently replaced by the
  /// other (arXiv 2606.30620, Figures 2/4/5). The colliding second source now
  /// falls back to a unique `xN`; a distinct stem, or the same stem to another
  /// type, keeps its readable name; the same source again is no collision.
  #[test]
  fn convert_dest_names_avoid_basename_collision() {
    let names = dests_of(vec![
      stem_request("figs/a/plot.pdf", "png"),
      stem_request("figs/b/plot.pdf", "png"),
      stem_request("figs/c/other.pdf", "png"),
      stem_request("figs/d/plot.eps", "svg"),
      stem_request("figs/a/plot.pdf", "png"),
    ]);
    assert_eq!(names, [
      "plot.png",
      "x1.png",
      "other.png",
      "plot.svg",
      "plot.png"
    ]);
    let names = dests_of(vec![
      stem_request("m1/chi2.pdf", "png"),
      stem_request("m3/chi2.pdf", "png"),
      stem_request("jk/chi2.pdf", "png"),
    ]);
    assert_eq!(names, ["chi2.png", "x1.png", "x2.png"]);
  }

  /// #6922 finding (reviewer): the `xN` fallback must not clobber a real source
  /// literally named `xN`. The tricky ordering is when the GENERATED `x1` is
  /// claimed FIRST (by a basename collision) and a real `figs/a/x1.pdf` arrives
  /// LAST — its stem `x1` is already taken, so it too must fall through to a
  /// fresh name rather than overwrite the generated `x1.png`.
  #[test]
  fn generated_xn_survives_a_later_literal_xn_source() {
    let names = dests_of(vec![
      stem_request("figs/b/plot.pdf", "png"),
      stem_request("figs/c/plot.pdf", "png"),
      stem_request("figs/a/x1.pdf", "png"),
    ]);
    assert_eq!(names, ["plot.png", "x1.png", "x2.png"]);
  }

  // ---- cross-platform child-process fixtures for run_with_timeout ----
  // Unix `true`/`sh`/`sleep` don't exist on Windows; use cmd/ping there so the
  // kill / exit-status / stderr-capture logic gets real coverage on both.

  /// A child that runs far longer than any test deadline (so the timeout kills
  /// it). `ping` is a bare exe — no shell wrapper — so `kill()` reaps it with no
  /// orphaned grandchild.
  fn spawn_slow_child() -> std::process::Command {
    let mut cmd;
    if cfg!(windows) {
      cmd = std::process::Command::new("ping");
      cmd.args(["-n", "11", "127.0.0.1"]);
    } else {
      cmd = std::process::Command::new("sleep");
      cmd.arg("10");
    }
    cmd
  }

  /// A child that exits 0 immediately (Unix `true` / Windows `cmd /C exit 0`).
  fn spawn_fast_ok() -> std::process::Command {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "cmd" } else { "true" });
    if cfg!(windows) {
      cmd.args(["/C", "exit 0"]);
    }
    cmd
  }

  /// A child that writes to stderr and exits non-zero. Returns the command and
  /// its program name (for the diagnostic assertion).
  fn spawn_stderr_fail() -> (std::process::Command, &'static str) {
    if cfg!(windows) {
      let mut cmd = std::process::Command::new("cmd");
      cmd.args(["/C", "echo boom on stderr 1>&2 & exit 3"]);
      (cmd, "cmd")
    } else {
      let mut cmd = std::process::Command::new("sh");
      cmd.arg("-c").arg("echo 'boom on stderr' >&2; exit 3");
      (cmd, "sh")
    }
  }

  /// `run_with_timeout` kills the child and says so when the
  /// process exceeds the deadline. The slow child stands in for any
  /// runaway subprocess (convert, gs, mutool, …).
  #[test]
  fn run_with_timeout_kills_slow_child() {
    let start = std::time::Instant::now();
    let cmd = spawn_slow_child();
    let result = Graphics::run_with_timeout(cmd, std::time::Duration::from_millis(200));
    let elapsed = start.elapsed();
    assert_eq!(result, Err(NoImage::Failed), "killed");
    // We expect around 200 ms (+ ≤ 50 ms poll interval + SIGKILL reap
    // overhead). Give it 2 s of slack for CI noise.
    assert!(
      elapsed < std::time::Duration::from_secs(2),
      "killed run should return quickly, took {:?}",
      elapsed
    );
  }

  /// Fast-completing child returns its real exit status, not a kill.
  #[test]
  fn run_with_timeout_returns_status_for_fast_child() {
    let cmd = spawn_fast_ok();
    let result = Graphics::run_with_timeout(cmd, std::time::Duration::from_secs(5));
    let status = result.expect("expected clean exit");
    assert!(status.success(), "a fast child should exit successfully");
  }

  /// Missing binary → `NotStarted`, not a panic.
  #[test]
  fn run_with_timeout_handles_spawn_failure() {
    let cmd = std::process::Command::new("/this/binary/does/not/exist/12345");
    let result = Graphics::run_with_timeout(cmd, std::time::Duration::from_secs(1));
    assert_eq!(result, Err(NoImage::NotStarted));
  }

  /// Explicit-threshold heuristic: PDF under threshold triggers SVG
  /// attempt, large PDF does not, non-PDF is always skipped.
  #[test]
  fn should_try_svg_path_explicit_threshold() {
    let tmp = TempDir::new("svg_gate");
    let small_pdf = tmp.join("small.pdf");
    let big_pdf = tmp.join("big.pdf");
    let png = tmp.join("raster.png");
    std::fs::write(&small_pdf, vec![0u8; 10 * 1024]).unwrap(); // 10 KB
    std::fs::write(&big_pdf, vec![0u8; 500 * 1024]).unwrap(); // 500 KB
    std::fs::write(&png, vec![0u8; 10 * 1024]).unwrap(); // PNG, irrelevant size

    // Under explicit threshold → true.
    assert!(Graphics::should_try_svg_path(
      small_pdf.to_str().unwrap(),
      200
    ));
    // At/over explicit threshold → false.
    assert!(!Graphics::should_try_svg_path(
      big_pdf.to_str().unwrap(),
      200
    ));
    // Non-PDF → always false even under threshold.
    assert!(!Graphics::should_try_svg_path(png.to_str().unwrap(), 200));
    // Missing file → false, not panic.
    assert!(!Graphics::should_try_svg_path("/no/such/file.pdf", 200));
  }

  /// Auto path (`threshold_kb == 0`): every PDF up to 500 KiB tries SVG,
  /// raster-bearing ones included (after PR 816). Uses the
  /// real fixtures (`cifar10_vector.pdf`, `pathological_vector.pdf`,
  /// `raster_with_image.pdf`) under `latexml_post/tests/fixtures/`.
  #[test]
  fn should_try_svg_path_auto_detect() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cifar = fixtures.join("cifar10_vector.pdf");
    let pathological = fixtures.join("pathological_vector.pdf");
    let raster = fixtures.join("raster_with_image.pdf");
    assert!(cifar.exists(), "fixture missing: {}", cifar.display());
    assert!(
      pathological.exists(),
      "fixture missing: {}",
      pathological.display()
    );
    assert!(raster.exists(), "fixture missing: {}", raster.display());

    // Vector PDFs → SVG path activated.
    assert!(
      Graphics::should_try_svg_path(cifar.to_str().unwrap(), 0),
      "vector-only PDF must trigger SVG path under auto-detect"
    );
    assert!(
      Graphics::should_try_svg_path(pathological.to_str().unwrap(), 0),
      "pgfplots-style vector PDF must trigger SVG path under auto-detect"
    );

    // A PDF with an image XObject tries SVG too (it may carry vector labels).
    assert!(
      Graphics::should_try_svg_path(raster.to_str().unwrap(), 0),
      "raster-bearing PDF must try the SVG path under the auto default"
    );

    // The 500 KiB bound is now the auto default's whole gate.
    let tmp = TempDir::new("auto_svg_bound");
    let at_bound = tmp.join("at_bound.pdf");
    std::fs::write(&at_bound, vec![0u8; 500 * 1024]).unwrap();
    assert!(Graphics::should_try_svg_path(at_bound.to_str().unwrap(), 0));
    let over_bound = tmp.join("over_bound.pdf");
    std::fs::write(&over_bound, vec![0u8; 500 * 1024 + 1]).unwrap();
    assert!(!Graphics::should_try_svg_path(
      over_bound.to_str().unwrap(),
      0
    ));
  }

  #[test]
  fn postscript_density_caps_huge_bounding_box() {
    let tmp = TempDir::new("ps_density");
    let normal = tmp.join("normal.eps");
    let huge = tmp.join("huge.eps");
    std::fs::write(
      &normal,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 567 567\n",
    )
    .unwrap();
    std::fs::write(
      &huge,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 14 14 11353 11353\n",
    )
    .unwrap();

    assert_eq!(
      Graphics::raster_density_for_source(normal.to_str().unwrap(), None),
      Graphics::DEFAULT_RASTER_DENSITY
    );
    assert_eq!(
      Graphics::raster_density_for_source(huge.to_str().unwrap(), None),
      13
    );
    assert_eq!(
      read_postscript_bounding_box(huge.to_str().unwrap()),
      Some((11339.0, 11339.0))
    );
  }

  #[test]
  fn pdf_density_caps_huge_page_box() {
    let dir = TempDir::new("pdf_density");
    let tmp = dir.join("page.pdf");
    std::fs::write(
      &tmp,
      b"%PDF-1.4
1 0 obj
<< /Type /Page /MediaBox [0 0 4218 2437] >>
endobj
",
    )
    .unwrap();

    assert_eq!(
      latexml_core::util::image::read_pdf_page_box(Path::new(tmp.to_str().unwrap()), 1),
      Some((4218.0, 2437.0))
    );
    assert_eq!(
      Graphics::raster_density_for_source(tmp.to_str().unwrap(), None),
      34
    );
  }

  /// A page is drawn at the density its own box allows: page 1 is 160x120 bp, page 5 4000x100 bp.
  #[test]
  fn a_page_s_density_is_capped_by_its_own_box() {
    let pdf = concat!(
      env!("CARGO_MANIFEST_DIR"),
      "/../tools/perfect_kernel/repros/graphics-post/page_sizes.pdf"
    );
    let density = |page| Graphics::raster_density_for_source(pdf, page);
    assert_eq!([density(None), density(Some(1)), density(Some(5))], [
      120, 120, 36
    ]);
  }

  /// The viewport dimensions come from the root `width`/`height`, the way a
  /// browser sizes an SVG — the `viewBox` is only a fallback (issue #696). Here
  /// `10cm`/`7.5cm` convert to 378×283 px (96 dpi); the disagreeing `viewBox`
  /// `0 0 640 480` is ignored for sizing. When the root carries no lengths, the
  /// viewBox is what remains.
  #[test]
  fn read_svg_dimensions_sizes_from_root_lengths() {
    let dir = TempDir::new("svg_dim");
    let tmp = dir.join("dims.svg");
    std::fs::write(
      &tmp,
      r#"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 480" width="10cm" height="7.5cm">
  <rect width="640" height="480" fill="black"/>
</svg>"#,
    )
    .unwrap();
    let dims = Graphics::read_svg_dimensions(tmp.to_str().unwrap()).expect("dims");
    assert_eq!(dims, (378, 283));
    // No root lengths → the viewBox is the fallback.
    let vb = dir.join("vb.svg");
    std::fs::write(
      &vb,
      r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 480"><rect/></svg>"#,
    )
    .unwrap();
    assert_eq!(
      Graphics::read_svg_dimensions(vb.to_str().unwrap()).expect("viewbox fallback"),
      (640, 480)
    );
  }

  /// A unit-bearing root length must be **converted**, not truncated. `123.7pt`
  /// is 123.7/72 in = 164.9 px; the previous reader dropped the `pt` and called
  /// it 124 px, so a `\includegraphics` of this file rendered at three quarters
  /// of its size (and, for `cm`/`in` sources, at a small fraction of it — issue
  /// 498 follow-up).
  #[test]
  fn read_svg_dimensions_falls_back_to_width_height() {
    let dir = TempDir::new("svg_dim_fallback");
    let tmp = dir.join("dims.svg");
    std::fs::write(
      &tmp,
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="123.7pt" height="99.4pt">
  <rect/>
</svg>"#,
    )
    .unwrap();
    let dims = Graphics::read_svg_dimensions(tmp.to_str().unwrap()).expect("dims");
    assert_eq!(dims, (165, 133));
  }

  /// The no-usable-geometry case must stay `None` all the way through, so the
  /// caller writes no `imagewidth`/`imageheight` at all. Emitting a bogus
  /// number here is worse than emitting nothing: with no attributes the browser
  /// uses the SVG's own intrinsic size, which is right.
  #[test]
  fn read_svg_dimensions_declines_a_percentage_sized_root() {
    let dir = TempDir::new("svg_dim_pct");
    let tmp = dir.join("dims.svg");
    std::fs::write(
      &tmp,
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%"><rect/></svg>"#,
    )
    .unwrap();
    assert_eq!(Graphics::read_svg_dimensions(tmp.to_str().unwrap()), None);
  }

  /// Three `<graphics>` nodes over one source: two differ only in their
  /// width, which sizes the `<img>` and not the file, one picks a page.
  /// `process` must coalesce the two widths into a single conversion and file
  /// and run a second one for the page — proven by counting the lines a fake
  /// `convert` on `PATH` appends to its log. A width edited and run again
  /// keeps the file's name (issue 995 review: `x1.png`, then `x2.png`, after
  /// each layout tweak).
  ///
  /// **The cache must be bypassed for this to mean anything.** The
  /// observable here is "how many converter subprocesses ran", and
  /// `graphics_cache` is content-addressed against a *host-persistent* root
  /// (`$XDG_CACHE_HOME/latexml-oxide/graphics`). With the cache live this
  /// test was self-poisoning: the first run stored the shim's output under a
  /// key derived from these fixed source bytes, and every later run was
  /// served from that entry, spawned nothing, and died on a missing log
  /// (issue 401). The two jobs also share one cache key — same bytes, page,
  /// density and extension, differing only in destination name — so even a
  /// pristine cache could serve job two from job one and see a single log
  /// line. `CachePolicy::Bypass` removes both, without touching any env var.
  #[test]
  #[cfg(unix)]
  fn process_coalesces_only_matching_conversion_options() {
    use std::os::unix::fs::PermissionsExt;

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };

    let tmp = TempDir::new("graphics_dedupe");
    let source = tmp.join("plot.ai");
    std::fs::write(&source, "%!PS-Adobe-3.0\n%%BoundingBox: 0 0 100 100\n").unwrap();
    let log = tmp.join("convert.log");
    let fake_convert = tmp.join("convert");
    // Log the args AND write a non-empty file at the dest (the last positional
    // arg) — `convert_image` now requires actual output, not just exit 0.
    // The log path is derived from `$0` (the kernel hands a shebang script its
    // resolved path, so PATH lookup still yields an absolute `dirname`) rather
    // than from an env var: one less process-global to synchronise.
    std::fs::write(
      &fake_convert,
      "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(dirname \"$0\")/convert.log\"\n\
       for a in \"$@\"; do d=\"$a\"; done\nprintf x > \"$d\"\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_convert).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_convert, perms).unwrap();
    // (Ghostscript, tried first on PostScript by content, fails here: the shim is what runs)
    let fake_gs = tmp.join("gs");
    std::fs::write(&fake_gs, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&fake_gs, std::fs::Permissions::from_mode(0o755)).unwrap();

    let old_path = std::env::var("PATH").unwrap_or_default();
    let mut env = EnvGuard::acquire();
    env.set("PATH", &format!("{}:{}", tmp.path().display(), old_path));
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="plot.ai" candidates="{0}" options="width=20pt"/>
  <graphics graphic="plot.ai" candidates="{0}" options="width=40pt"/>
  <graphics graphic="plot.ai" candidates="{0}" options="width=20pt,page=2"/>
</document>"#,
      source.display()
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(tmp.join("out.html").display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    assert_eq!(nodes.len(), 3);

    let docs = graphics.process(doc, nodes).unwrap();
    let out = docs[0].to_xml_string();
    let log_contents = std::fs::read_to_string(&log).unwrap_or_else(|e| {
      panic!(
        "fake `convert` never ran: no log at {} ({e}). The shim is on PATH and the cache is \
         bypassed, so `process` should have spawned it.",
        log.display()
      )
    });
    assert_eq!(
      log_contents.lines().count(),
      2,
      "two widths of one source and page should coalesce, but another page needs a conversion \
       of its own; convert log was:\n{log_contents}"
    );
    assert_eq!(out.matches(r#"imagesrc="plot.png""#).count(), 2);
    assert_eq!(out.matches(r#"imagesrc="x1.png""#).count(), 1);
    // The width edited, a second run into the folder: the same names.
    let edited = xml
      .replace("width=40pt", "width=30pt")
      .replace("width=20pt", "width=25pt");
    let doc_opts = PostDocumentOptions {
      destination: Some(tmp.join("out.html").display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&edited, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    assert_eq!(out.matches(r#"imagesrc="plot.png""#).count(), 2);
    assert_eq!(out.matches(r#"imagesrc="x1.png""#).count(), 1);
  }

  /// A vector render is cropped through its root `viewBox`, which spans the
  /// PDF page in bp; `width`/`height` shrink with it in their own units
  /// (`mutool` writes them unitless, `pdftocairo` in `pt`). A box keeping the
  /// whole page leaves the file alone. 2605.06510 `trim=0cm 0.25cm 0cm 0cm`.
  #[test]
  fn crop_svg_narrows_the_view_box() {
    let root = |w: &str, h: &str| {
      format!(
        r#"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="{w}" height="{h}" viewBox="0 0 200 100">
<rect width="200" height="100"/>
</svg>
"#
      )
    };
    let trim = GraphicxOp::Trim {
      l: 100.0,
      b: 0.0,
      r: 0.0,
      t: 50.0,
    };
    let text = Graphics::crop_svg(&root("200", "100"), &trim)
      .unwrap()
      .unwrap();
    assert_eq!(
      latexml_core::util::image::svg_root_tag(&text),
      Some(
        r#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="100" height="50" viewBox="100 50 100 50""#
      ),
      "{text}"
    );
    assert!(
      text.contains(r#"<rect width="200" height="100"/>"#),
      "{text}"
    );
    let viewport = GraphicxOp::Clip {
      l: 0.0,
      b: 0.0,
      r: 100.0,
      t: 50.0,
    };
    let text = Graphics::crop_svg(&root("200pt", "100pt"), &viewport)
      .unwrap()
      .unwrap();
    assert_eq!(
      latexml_core::util::image::svg_root_tag(&text),
      Some(
        r#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="100pt" height="50pt" viewBox="0 50 100 50""#
      ),
      "{text}"
    );
    let whole = GraphicxOp::Clip {
      l: 0.0,
      b: 0.0,
      r: 200.0,
      t: 100.0,
    };
    assert_eq!(Graphics::crop_svg(&root("200", "100"), &whole), Ok(None));
    // Past the page: a margin, as pdflatex prints it (2605.06510's colorbars, `trim=0cm -4cm 0cm 0cm`).
    let past = GraphicxOp::Trim {
      l: 100.0,
      b: 50.0,
      r: -100.0,
      t: -50.0,
    };
    let text = Graphics::crop_svg(&root("200", "100"), &past)
      .unwrap()
      .unwrap();
    assert!(
      text.contains(r#"width="200" height="100" viewBox="100 -50 200 100""#),
      "{text}"
    );
  }

  /// `trim=`/`viewport=` crop a raster's pixels (Perl `Util/Image.pm` L400-418
  /// `Crop`; with or without `clip`, as Perl's "we'll just clip in all cases",
  /// L180-185), and the cropped or rotated raster gets a file of its own: the
  /// plain use keeps the untouched copy, which `angle=` used to rotate in place.
  /// Before, the uncropped image was squeezed into the trimmed box (2510.17772
  /// Fig 7). Needs ImageMagick; without it the test says so and returns.
  #[test]
  fn trim_and_viewport_crop_the_raster_into_its_own_file() {
    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    // Sibling tests put a fake `convert` on PATH under this lock.
    let _env = EnvGuard::acquire();
    let convert = im_convert_program();
    let magick = |args: &[&str]| {
      std::process::Command::new(convert)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    if magick(&["-version"]).is_none() {
      latexml_core::util::test_skip::skip_this(&format!("no `{convert}`"));
      return;
    }
    let tmp = TempDir::new("graphics_trim_crop");
    let img = tmp.join("img.png");
    // 200×100 with no resolution chunk, so 72 dpi (1 px = 1 bp): red and lime
    // over blue and yellow.
    magick(&[
      "-size",
      "100x50",
      "xc:red",
      "xc:lime",
      "+append",
      "(",
      "-size",
      "100x50",
      "xc:blue",
      "xc:yellow",
      "+append",
      ")",
      "-append",
      "-define",
      "png:exclude-chunk=pHYs,date,time",
      img.to_str().unwrap(),
    ])
    .expect("make the quadrant PNG");
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let trim = "trim=100.375pt 0.0pt 0.0pt 50.1875pt";
    let viewport = "viewport=0.0pt 0.0pt 100.375pt 50.1875pt";
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="img" candidates="{0}" options="{trim},clip=true" xml:id="g1"/>
  <graphics graphic="img" candidates="{0}" options="{viewport},clip=true" xml:id="g2"/>
  <graphics graphic="img" candidates="{0}" options="{trim}" xml:id="g3"/>
  <graphics graphic="img" candidates="{0}" options="angle=90" xml:id="g4"/>
  <graphics graphic="img" candidates="{0}" xml:id="g5"/>
</document>"#,
      img.display()
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    let attr = |id: &str, name: &str| -> String {
      let at = out.find(&format!(r#"xml:id="{id}""#)).expect(id);
      let start = out[..at].rfind('<').unwrap();
      let element = &out[start..at + out[at..].find('>').unwrap()];
      let key = format!(r#" {name}=""#);
      let value = &element[element
        .find(&key)
        .unwrap_or_else(|| panic!("{name}: {out}"))
        + key.len()..];
      value[..value.find('"').unwrap()].to_string()
    };
    // The size and the colours of each use's output raster.
    let raster = |id: &str| {
      let file = dest.parent().unwrap().join(attr(id, "imagesrc"));
      let file = file.to_str().unwrap();
      let size = magick(&[file, "-format", "%wx%h", "info:"]).unwrap();
      let histogram = magick(&[file, "-format", "%c", "histogram:info:-"]).unwrap();
      let mut colours: Vec<String> = histogram
        .split_whitespace()
        .filter(|w| w.starts_with('#') && w.len() >= 7)
        .map(|w| w[..7].to_string())
        .collect();
      colours.sort();
      (size, colours)
    };
    let one = |c: &str| vec![c.to_string()];
    assert_eq!(raster("g1"), ("100x50".into(), one("#FFFF00")), "{out}");
    assert_eq!(raster("g2"), ("100x50".into(), one("#0000FF")), "{out}");
    assert_eq!(raster("g3"), ("100x50".into(), one("#FFFF00")), "{out}");
    assert_eq!(raster("g4").0, "100x200", "{out}");
    let all: Vec<String> = ["#0000FF", "#00FF00", "#FF0000", "#FFFF00"]
      .map(String::from)
      .to_vec();
    assert_eq!(raster("g5"), ("200x100".into(), all), "{out}");
    assert_eq!(attr("g5", "imagesrc"), "img.png", "{out}");
    for id in ["g1", "g2", "g3", "g4"] {
      assert_ne!(
        attr(id, "imagesrc"),
        "img.png",
        "{id} must not share the plain copy: {out}"
      );
    }
    let size = |id: &str| (attr(id, "imagewidth"), attr(id, "imageheight"));
    // 72 dpi pixels shown at 96: 100x50 px is 133.33x66.67.
    assert_eq!(size("g1"), ("133".into(), "67".into()), "{out}");
    assert_eq!(size("g4"), ("133".into(), "267".into()), "{out}");
  }

  /// A converter is reparented only when its parent is no longer the process that spawned it: a spawner that is
  /// itself PID 1 (`latexml_oxide` as a container's entrypoint) keeps its converters (every one exited 127 in the
  /// 0.8.0 images, witness 1805.04904), and an orphan adopted by init or by a subreaper is caught.
  #[cfg(target_os = "linux")]
  #[test]
  fn a_converter_whose_spawner_is_pid_one_runs() {
    assert!(!reparented(1, 1), "a converter spawned by PID 1 must run");
    assert!(!reparented(4242, 4242));
    assert!(
      reparented(4242, 1),
      "an orphan adopted by init must not run unwatched"
    );
    assert!(
      reparented(4242, 77),
      "an orphan adopted by a subreaper must not run unwatched"
    );
  }

  /// A PDF or EPS is cropped in the pixels it is rendered at, its render density over 72 per bp, and a raster in its
  /// own (its dpi over 72), as pdfTeX trims the box in bp (2011.13011 fig3.pdf: 5669 bp at 26 dpi was cropped at 72,
  /// keeping 998×639 pixels of 2048×2048 for 1669×1539). Fixtures `tests/fixtures/trim_quadrants{,_huge}.tex`; each
  /// row keeps one quadrant. Needs ImageMagick and Ghostscript; without them the test says so and returns.
  #[test]
  fn a_vector_render_is_cropped_at_its_density() {
    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    let _env = EnvGuard::acquire();
    let convert = im_convert_program();
    let run = |program: &str, args: &[&str]| {
      std::process::Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    for (program, probe) in [(convert, "-version"), (gs_program(), "--version")] {
      if run(program, &[probe]).is_none() {
        latexml_core::util::test_skip::skip_this(&format!("no `{program}`"));
        return;
      }
    }
    let tmp = TempDir::new("graphics_vector_crop");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for name in ["trim_quadrants.pdf", "trim_quadrants_huge.pdf"] {
      std::fs::copy(fixtures.join(name), tmp.join(name)).unwrap();
    }
    // trim_quadrants.pdf's page 1 as an EPS, and a 300-dpi PNG of 144x72 bp.
    let eps = "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 216 108\n%%EndComments\n\
               1 0 0 setrgbcolor 0 54 108 54 rectfill 0 1 0 setrgbcolor 108 54 108 54 rectfill\n\
               0 0 1 setrgbcolor 0 0 108 54 rectfill 1 1 0 setrgbcolor 108 0 108 54 rectfill\nshowpage\n";
    std::fs::write(tmp.join("trim_quadrants.eps"), eps).unwrap();
    let png = tmp.join("q300.png");
    run(convert, &[
      "-size",
      "300x150",
      "xc:red",
      "xc:lime",
      "+append",
      "(",
      "-size",
      "300x150",
      "xc:blue",
      "xc:yellow",
      "+append",
      ")",
      "-append",
      "-units",
      "PixelsPerInch",
      "-density",
      "300",
      png.to_str().unwrap(),
    ])
    .expect("make the 300-dpi PNG");
    // graphicx's lengths in pt, as the engine writes them: 108bp = 108.405pt, 54bp = 54.2025pt.
    let rows = [
      (
        "pdf",
        "trim_quadrants.pdf",
        "trim=108.405pt 0.0pt 0.0pt 54.2025pt,clip=true",
        "180x90",
        "#FFFF00",
      ),
      (
        "viewport",
        "trim_quadrants.pdf",
        "viewport=0.0pt 0.0pt 108.405pt 54.2025pt,clip=true",
        "180x90",
        "#0000FF",
      ),
      (
        "page2",
        "trim_quadrants.pdf",
        "page=2,trim=0.0pt 108.405pt 54.2025pt 0.0pt,clip=true",
        "90x180",
        "#00FFFF",
      ),
      (
        "angle",
        "trim_quadrants.pdf",
        "trim=108.405pt 0.0pt 0.0pt 54.2025pt,clip=true,angle=90",
        "90x180",
        "#FFFF00",
      ),
      (
        "huge",
        "trim_quadrants_huge.pdf",
        "trim=3011.25pt 0.0pt 0.0pt 1505.625pt,clip=true",
        "1000x500",
        "#FFFF00",
      ),
      (
        "eps",
        "trim_quadrants.eps",
        "trim=108.405pt 0.0pt 0.0pt 54.2025pt,clip=true",
        "180x90",
        "#FFFF00",
      ),
      (
        "png300",
        "q300.png",
        "trim=72.27pt 0.0pt 0.0pt 36.135pt,clip=true",
        "300x150",
        "#FFFF00",
      ),
    ];
    // A PDF is rasterized by mutool or pdftocairo; without either, only the ImageMagick/Ghostscript fallback is
    // left, which the PDF rows do not exercise (on Windows CI it left them unconverted). Those rows are then skipped
    // visibly, and fail where `LATEXML_SVG_TESTS` says the converters are installed (Linux CI); the EPS and PNG rows
    // still run.
    let pdf_rasterizer = ["mutool", "pdftocairo"].iter().any(|tool| {
      std::process::Command::new(tool)
        .arg("--version")
        .output()
        .is_ok()
    });
    if !pdf_rasterizer {
      assert!(
        std::env::var_os("LATEXML_SVG_TESTS").is_none(),
        "LATEXML_SVG_TESTS is set but neither mutool nor pdftocairo is on PATH"
      );
      latexml_core::util::test_skip::skip_this(
        "the PDF rows: neither mutool nor pdftocairo on PATH",
      );
    }
    let rows: Vec<_> = rows
      .into_iter()
      .filter(|(_, file, ..)| pdf_rasterizer || !file.ends_with(".pdf"))
      .collect();
    let nodes: String = rows
      .iter()
      .map(|(id, file, options, ..)| {
        let path = tmp.join(file);
        format!(
          r#"<graphics graphic="{file}" candidates="{}" options="{options}" xml:id="{id}"/>"#,
          path.display()
        )
      })
      .collect();
    let xml = format!(
      r#"<?xml version="1.0"?><document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">{nodes}</document>"#
    );
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    // A PDF over the 1 KiB threshold is rasterized, as a large or raster-bearing one is.
    let mut graphics = Graphics::new(None, true)
      .with_svg_threshold_kb(1)
      .with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    let kept = |id: &str| {
      let at = out.find(&format!(r#"xml:id="{id}""#)).expect(id);
      let element = &out[out[..at].rfind('<').unwrap()..at + out[at..].find('>').unwrap()];
      let src = element
        .split(r#"imagesrc=""#)
        .nth(1)
        .unwrap_or_else(|| panic!("{element}"));
      let file = dest.parent().unwrap().join(&src[..src.find('"').unwrap()]);
      let file = file.to_str().unwrap();
      let got = run(convert, &[file, "-format", "%wx%h", "info:"]).unwrap();
      let histogram = run(convert, &[file, "-format", "%c", "histogram:info:-"]).unwrap();
      let mut colours: Vec<&str> = histogram
        .split_whitespace()
        .filter(|w| w.starts_with('#') && w.len() >= 7)
        .map(|w| &w[..7])
        .collect();
      colours.sort();
      format!("{id} {} {}", got, colours.join(","))
    };
    let got: Vec<String> = rows.iter().map(|row| kept(row.0)).collect();
    let want: Vec<String> = rows
      .iter()
      .map(|(id, _, _, size, colour)| format!("{id} {size} {colour}"))
      .collect();
    assert_eq!(got, want, "{out}");
  }

  /// Post-process `rows` (id, candidates joined by `,`, options) from `src` into `dest`, as `<graphics>` nodes; per
  /// row the object's file and size, and an SVG's root `width`x`height`, `viewBox` and `preserveAspectRatio`, or for
  /// another file whether it holds its first candidate's bytes. `None` when neither SVG tool is installed.
  fn sized_render_rows(
    test: &str,
    src: &Path,
    dest: &Path,
    rows: &[(&str, &str, &str)],
  ) -> Option<Vec<(String, bool)>> {
    use latexml_core::util::image::{svg_attr_value, svg_root_tag};

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    if !["mutool", "pdftocairo"]
      .iter()
      .any(|tool| svg_tool_or_skip(tool, test))
    {
      return None;
    }
    let nodes: String = rows
      .iter()
      .map(|(id, files, options)| {
        let candidates: Vec<String> = files
          .split(',')
          .map(|f| src.join(f).display().to_string())
          .collect();
        format!(
          r#"<graphics graphic="{}" candidates="{}" options="{options}" xml:id="{id}"/>"#,
          files.split(',').next().unwrap(),
          candidates.join(",")
        )
      })
      .collect();
    let xml = format!(
      r#"<?xml version="1.0"?><document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">{nodes}</document>"#
    );
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(src.display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    let attr = |element: &str, name: &str| {
      svg_attr_value(element, name)
        .map(str::to_string)
        .unwrap_or_default()
    };
    let seen = |&(id, files, _): &(&str, &str, &str)| {
      let at = out.find(&format!(r#"xml:id="{id}""#)).expect(id);
      let element = &out[out[..at].rfind('<').unwrap()..at + out[at..].find('>').unwrap()];
      let file_src = attr(element, "imagesrc");
      let object = format!(
        "{file_src} {}x{}",
        attr(element, "imagewidth"),
        attr(element, "imageheight")
      );
      let file = std::fs::read(dest.parent().unwrap().join(&file_src)).unwrap();
      if !file_src.ends_with(".svg") {
        let first = files.split(',').next().unwrap();
        return (object, file == std::fs::read(src.join(first)).unwrap());
      }
      let text = String::from_utf8(file).unwrap();
      let root = svg_root_tag(&text).unwrap();
      let root = format!(
        "{} {}x{} viewBox={} par={}",
        file_src,
        attr(root, "width"),
        attr(root, "height"),
        attr(root, "viewBox"),
        attr(root, "preserveAspectRatio")
      );
      (format!("{object} | {root}"), true)
    };
    Some(rows.iter().map(seen).collect())
  }

  /// A sized vector render is its display size, as Perl's raster is (`Util/Image.pm` L382-389): the SVG root's
  /// `width`/`height` are the `<object>`'s, its `viewBox` the render's, and each size is a file of its own, the first
  /// the stem. A stylesheet that sizes the object `auto` (ar5iv.css) otherwise showed the render's own size (1605.07806).
  /// A non-positive factor (`scale=-1` turns the figure, `width=-100pt` reflects it) keeps the natural render: its root
  /// sized 1x1 hid the figure.
  #[test]
  fn a_sized_vector_render_carries_its_display_size() {
    let tmp = TempDir::new("graphics_svg_size");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for name in ["trim_quadrants.pdf", "grid64.png"] {
      std::fs::copy(fixtures.join(name), tmp.join(name)).unwrap();
    }
    // (id, source, options); trim_quadrants.pdf's page 1 is 216x108 bp.
    let rows = [
      (
        "height",
        "trim_quadrants.pdf",
        "height=170.0pt,keepaspectratio=true",
      ),
      (
        "again",
        "trim_quadrants.pdf",
        "height=170.0pt,keepaspectratio=true",
      ),
      (
        "width",
        "trim_quadrants.pdf",
        "width=345.0pt,keepaspectratio=true",
      ),
      ("natural", "trim_quadrants.pdf", ""),
      (
        "trim",
        "trim_quadrants.pdf",
        "trim=108.405pt 0.0pt 0.0pt 54.2025pt,clip=true,width=100.0pt",
      ),
      (
        "stretch",
        "trim_quadrants.pdf",
        "width=100.0pt,height=100.0pt",
      ),
      ("scale", "trim_quadrants.pdf", "scale=0.5"),
      ("xscale", "trim_quadrants.pdf", "xscale=0.5"),
      ("raster", "grid64.png", "width=100.0pt,keepaspectratio=true"),
      ("negscale", "trim_quadrants.pdf", "scale=-1"),
      (
        "negwidth",
        "trim_quadrants.pdf",
        "width=-100.0pt,keepaspectratio=true",
      ),
    ];
    let dest = tmp.join("out").join("out.html");
    let Some(got) = sized_render_rows(
      "a_sized_vector_render_carries_its_display_size",
      tmp.path(),
      &dest,
      &rows,
    ) else {
      return;
    };
    // A non-positive factor's file is the natural render; `scale=-1`'s object is its size (pdflatex's ink 216.8 x
    // 108.4 pt, its box -216.8pt wide), `width=-100pt`'s 1x1 (pre-existing).
    let natural = "x2.svg 216ptx108pt viewBox=0 0 216 108 par=";
    let want: Vec<(String, bool)> = [
      "trim_quadrants.svg 452x226 | trim_quadrants.svg 452x226 viewBox=0 0 216 108 par="
        .to_string(),
      "trim_quadrants.svg 452x226 | trim_quadrants.svg 452x226 viewBox=0 0 216 108 par="
        .to_string(),
      "x1.svg 459x230 | x1.svg 459x230 viewBox=0 0 216 108 par=".to_string(),
      format!("x2.svg 288x144 | {natural}"),
      "x3.svg 133x67 | x3.svg 133x67 viewBox=108 54 108 54 par=".to_string(),
      "x4.svg 133x133 | x4.svg 133x133 viewBox=0 0 216 108 par=none".to_string(),
      "x5.svg 144x72 | x5.svg 144x72 viewBox=0 0 216 108 par=".to_string(),
      "x6.svg 144x144 | x6.svg 144x144 viewBox=0 0 216 108 par=none".to_string(),
      "grid64.png 133x133".to_string(),
      format!("x2.svg 288x144 | {natural}"),
      format!("x2.svg 1x1 | {natural}"),
    ]
    .into_iter()
    .map(|row| (row, true))
    .collect();
    assert_eq!(got, want);
  }

  /// Converted again in place (the destination the source's directory), a figure reads the author's PDF, not the
  /// `<stem>.svg` our first run wrote beside it (its cache records it, OD #1157 (7)): every run gives the same names
  /// and roots, and a crop stays cropped (it was copied uncropped, with a Warning). The stem beside the source is the
  /// natural render's, so a run without the cache, which reads it back, still shows the natural figure at its size.
  #[test]
  fn a_figure_converted_in_place_again_reads_the_authors_source() {
    let tmp = TempDir::new("graphics_svg_inplace");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    std::fs::copy(
      fixtures.join("trim_quadrants.pdf"),
      tmp.join("trim_quadrants.pdf"),
    )
    .unwrap();
    let test = "a_figure_converted_in_place_again_reads_the_authors_source";
    let dest = tmp.join("inplace.html");
    // graphicx lists every `trim_quadrants.*` it finds, the earlier runs' outputs too.
    let run = || {
      let files: Vec<&str> = ["pdf", "png", "svg"]
        .into_iter()
        .filter(|ext| tmp.join(&format!("trim_quadrants.{ext}")).exists())
        .map(|ext| match ext {
          "pdf" => "trim_quadrants.pdf",
          "png" => "trim_quadrants.png",
          _ => "trim_quadrants.svg",
        })
        .collect();
      let files = files.join(",");
      sized_render_rows(test, tmp.path(), &dest, &[
        ("wide", &files, "width=200.0pt,keepaspectratio=true"),
        ("natural", &files, ""),
        ("low", &files, "height=40.0pt,keepaspectratio=true"),
        (
          "trim",
          &files,
          "trim=108.405pt 0.0pt 0.0pt 54.2025pt,clip=true",
        ),
      ])
    };
    let Some(first) = run() else {
      return;
    };
    let want: Vec<(String, bool)> = [
      "x1.svg 266x133 | x1.svg 266x133 viewBox=0 0 216 108 par=",
      "trim_quadrants.svg 288x144 | trim_quadrants.svg 216ptx108pt viewBox=0 0 216 108 par=",
      "x2.svg 107x54 | x2.svg 107x54 viewBox=0 0 216 108 par=",
      "x3.svg 144x72 | x3.svg 108ptx54pt viewBox=108 54 108 54 par=",
    ]
    .into_iter()
    .map(|row| (row.to_string(), true))
    .collect();
    assert_eq!(first, want);
    assert_eq!(run().unwrap(), want, "the second run");
    assert_eq!(run().unwrap(), want, "the third run");
    let mut files: Vec<String> = std::fs::read_dir(tmp.path())
      .unwrap()
      .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
      .filter(|name| !name.starts_with("LaTeXML-oxide.cache") && !name.starts_with("inplace"))
      .collect();
    files.sort();
    assert_eq!(files, [
      "trim_quadrants.pdf",
      "trim_quadrants.svg",
      "x1.svg",
      "x2.svg",
      "x3.svg"
    ]);
    for side in ["", "-wal", "-shm"] {
      let _ = std::fs::remove_file(tmp.join(&format!("LaTeXML-oxide.cache{side}")));
    }
    let natural = &run().unwrap()[1].0;
    assert!(
      natural.contains(" 288x144 | ") && natural.ends_with(" 216ptx108pt viewBox=0 0 216 108 par="),
      "without the cache: {natural}"
    );
  }

  /// A crop's routing and size, with a fake `convert` that logs its arguments
  /// and writes a placeholder: a 200×100 PNG with `trim=100 0 0 50,clip` gets a
  /// file of its own, cropped `100x50+100+50` and shown 100×50 — `x2.png`, as
  /// the author's own plain `x1.png` is copied beside it and must not be
  /// overwritten. `trim=0 0 0 0` (with `clip`, a common idiom) crops nothing,
  /// so that PNG is only copied — no `convert` run, and no warning: a raster is
  /// never refused.
  #[test]
  #[cfg(unix)]
  fn a_crop_gets_its_own_file_and_a_zero_trim_none() {
    use std::os::unix::fs::PermissionsExt;

    use latexml_core::common::error::{LogStatus, get_status};

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };

    let tmp = TempDir::new("graphics_crop_route");
    // A PNG signature and IHDR: all the size readers consult.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&200u32.to_be_bytes());
    png.extend_from_slice(&100u32.to_be_bytes());
    png.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    png.extend_from_slice(&[0u8; 16]);
    let img = tmp.join("img.png");
    std::fs::write(&img, &png).unwrap();
    // The author's own `x1.png`, another picture (a byte past its header).
    let authors_png = [png.clone(), vec![1]].concat();
    let authors_x1 = tmp.join("x1.png");
    std::fs::write(&authors_x1, &authors_png).unwrap();
    let log = tmp.join("convert.log");
    let fake_convert = tmp.join("convert");
    std::fs::write(
      &fake_convert,
      "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(dirname \"$0\")/convert.log\"\n\
       for a in \"$@\"; do d=\"$a\"; done\nprintf x > \"$d\"\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_convert).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_convert, perms).unwrap();
    let mut env = EnvGuard::acquire();
    let old_path = std::env::var("PATH").unwrap_or_default();
    env.set("PATH", &format!("{}:{}", tmp.path().display(), old_path));

    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="img" candidates="{0}" options="trim=100.375pt 0.0pt 0.0pt 50.1875pt,clip=true" xml:id="g1"/>
  <graphics graphic="img" candidates="{0}" options="trim=0.0pt 0.0pt 0.0pt 0.0pt,clip=true" xml:id="g2"/>
  <graphics graphic="x1" candidates="{1}" xml:id="g3"/>
  <graphics graphic="img" candidates="{0}" options="trim=-100.375pt 0.0pt 0.0pt 0.0pt,clip=true" xml:id="g4"/>
</document>"#,
      img.display(),
      authors_x1.display()
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let warnings = get_status(LogStatus::Warning);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    assert_eq!(get_status(LogStatus::Warning), warnings, "{out}");
    let invocations = std::fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(invocations.lines().count(), 2, "{invocations}");
    assert!(
      invocations.contains("-crop 100x50+100+50 +repage"),
      "{invocations}"
    );
    // A negative trim adds a margin, as pdflatex prints it (Perl clamps the box).
    assert!(
      invocations.contains("-background none -extent 300x100-100+0 +repage"),
      "{invocations}"
    );
    // 72 dpi pixels shown at 96.
    for (id, src, w, h) in [
      ("g1", "x2.png", 133, 67),
      ("g2", "img.png", 267, 133),
      ("g3", "x1.png", 267, 133),
      ("g4", "x3.png", 400, 133),
    ] {
      let at = out.find(&format!(r#"xml:id="{id}""#)).unwrap();
      let element = &out[out[..at].rfind('<').unwrap()..at + out[at..].find('>').unwrap()];
      for attr in [
        format!(r#"imagesrc="{src}""#),
        format!(r#"imagewidth="{w}""#),
        format!(r#"imageheight="{h}""#),
      ] {
        assert!(element.contains(&attr), "{id}: {attr} missing in {element}");
      }
    }
    let copied = std::fs::read(dest.parent().unwrap().join("x1.png")).unwrap();
    assert_eq!(
      copied, authors_png,
      "the author's x1.png must reach the output unchanged"
    );
  }

  /// #791: `page=` on a single-page format (SVG, PNG, JPEG) selects nothing, as pdfTeX ignores it on a PNG:
  /// the source is copied as it is, with its size, exactly as without `page=` — never re-encoded by `convert`.
  #[test]
  #[cfg(unix)]
  fn a_single_page_source_ignores_page() {
    use std::os::unix::fs::PermissionsExt;

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };

    let tmp = TempDir::new("graphics_single_page");
    let svg_body = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100pt" height="50pt" viewBox="0 0 100 50"><rect/></svg>"#;
    let svg = tmp.join("draw.svg");
    std::fs::write(&svg, svg_body).unwrap();
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    png.extend_from_slice(&13u32.to_be_bytes());
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&200u32.to_be_bytes());
    png.extend_from_slice(&100u32.to_be_bytes());
    png.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    png.extend_from_slice(&[0u8; 16]);
    let img = tmp.join("img.png");
    std::fs::write(&img, &png).unwrap();
    // A baseline JPEG's SOF0 frame header: 200 x 100.
    let jpg_bytes: &[u8] = &[
      0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x64, 0x00, 0xC8, 0x03, 0x01, 0x22, 0x00,
      0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
    ];
    let jpg = tmp.join("pic.jpg");
    std::fs::write(&jpg, jpg_bytes).unwrap();

    let log = tmp.join("convert.log");
    let fake_convert = tmp.join("convert");
    std::fs::write(
      &fake_convert,
      "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(dirname \"$0\")/convert.log\"\n\
       for a in \"$@\"; do d=\"$a\"; done\nprintf x > \"$d\"\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_convert).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_convert, perms).unwrap();
    let mut env = EnvGuard::acquire();
    let old_path = std::env::var("PATH").unwrap_or_default();
    env.set("PATH", &format!("{}:{}", tmp.path().display(), old_path));

    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="draw" candidates="{0}" options="page=1" xml:id="g1"/>
  <graphics graphic="draw" candidates="{0}" xml:id="g2"/>
  <graphics graphic="draw" candidates="{0}" options="page=2" xml:id="g3"/>
  <graphics graphic="img" candidates="{1}" options="page=2" xml:id="g4"/>
  <graphics graphic="pic" candidates="{2}" options="page=1" xml:id="g5"/>
</document>"#,
      svg.display(),
      img.display(),
      jpg.display()
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let out = graphics.process(doc, nodes).unwrap()[0].to_xml_string();
    let invocations = std::fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(invocations, "", "no single-page source reaches `convert`");
    let element = |id: &str| {
      let at = out.find(&format!(r#"xml:id="{id}""#)).unwrap();
      let tag = &out[out[..at].rfind('<').unwrap()..at + out[at..].find('>').unwrap()];
      let attr = |name: &str| {
        let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(tag[at..at + tag[at..].find('"')?].to_string())
      };
      (attr("imagesrc"), attr("imagewidth"), attr("imageheight"))
    };
    let svg_size = element("g2");
    assert_eq!(svg_size.0.as_deref(), Some("draw.svg"), "{out}");
    assert!(svg_size.1.is_some() && svg_size.2.is_some(), "{out}");
    for id in ["g1", "g3"] {
      assert_eq!(element(id), svg_size, "{id}: as without page=; {out}");
    }
    // 200x100 px stating no resolution: 72 dpi, shown at 96.
    let raster = |src: &str| {
      (
        Some(src.to_string()),
        Some("267".to_string()),
        Some("133".to_string()),
      )
    };
    assert_eq!(element("g4"), raster("img.png"), "{out}");
    assert_eq!(element("g5"), raster("pic.jpg"), "{out}");
    let out_dir = dest.parent().unwrap();
    assert_eq!(
      std::fs::read_to_string(out_dir.join("draw.svg")).unwrap(),
      svg_body
    );
    assert_eq!(std::fs::read(out_dir.join("img.png")).unwrap(), png);
    assert_eq!(std::fs::read(out_dir.join("pic.jpg")).unwrap(), jpg_bytes);
  }

  /// `angle=` on a **non-raster** source must not reach `convert`.
  ///
  /// Perl `Post/Graphics.pm` L264-271 refuses non-scaling transforms on a type
  /// whose `raster` property is false, warns `limitation`, and trivializes the
  /// transform. Rust's `svg` entry carries `raster: Some(false)` but nothing
  /// read it, so `Plan::Copy` handed IM a vector source and a `.svg`
  /// destination — IM rasterizes via its SVG delegate and writes the raster
  /// back under the `.svg` name, leaving the bundle with a file that is no
  /// longer the drawing it claims to be.
  ///
  /// A fake `convert` on PATH makes this observable without ImageMagick: it
  /// logs its arguments and overwrites its destination, so "never invoked" is
  /// the absence of a log AND an unchanged destination file. The raster half of
  /// the contract still has to hold, so the same document rotates a PNG.
  #[test]
  #[cfg(unix)]
  fn rotation_is_dropped_for_non_raster_sources_but_kept_for_raster() {
    use std::os::unix::fs::PermissionsExt;

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };

    let tmp = TempDir::new("graphics_nonraster_rotate");
    let svg_body = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 40"><rect/></svg>"#;
    let svg = tmp.join("draw.svg");
    std::fs::write(&svg, svg_body).unwrap();
    // A 1×1 PNG: enough for `imagesize`, and a raster type, so it MUST rotate.
    let png = tmp.join("dot.png");
    std::fs::write(&png, ONE_PIXEL_PNG).unwrap();

    let log = tmp.join("convert.log");
    let fake_convert = tmp.join("convert");
    std::fs::write(
      &fake_convert,
      "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(dirname \"$0\")/convert.log\"\n\
       for a in \"$@\"; do d=\"$a\"; done\nprintf x > \"$d\"\nexit 0\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_convert).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_convert, perms).unwrap();

    let old_path = std::env::var("PATH").unwrap_or_default();
    let mut env = EnvGuard::acquire();
    env.set("PATH", &format!("{}:{}", tmp.path().display(), old_path));

    let dest = tmp.join("sub").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="draw" candidates="{}" options="angle=90" xml:id="g1"/>
  <graphics graphic="dot" candidates="{}" options="angle=90" xml:id="g2"/>
</document>"#,
      svg.display(),
      png.display()
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    assert_eq!(nodes.len(), 2);
    graphics.process(doc, nodes).unwrap();

    let out_svg = dest.parent().unwrap().join("draw.svg");
    assert_eq!(
      std::fs::read_to_string(&out_svg).ok().as_deref(),
      Some(svg_body),
      "the copied SVG must be the original drawing, not a `convert` rewrite"
    );
    // One line per invocation; the turn line names its source AND its scratch
    // file, so match lines rather than occurrences.
    let invocations = std::fs::read_to_string(&log).unwrap_or_default();
    let calls_for = |name: &str| invocations.lines().filter(|l| l.contains(name)).count();
    assert_eq!(
      calls_for("draw.svg"),
      0,
      "`convert` must not be invoked for a non-raster source; log was:\n{invocations}"
    );
    // The rotated raster is a file of its own (`xN.png`), turned once.
    assert_eq!(
      calls_for("-rotate"),
      1,
      "a raster source with angle= must still be rotated; log was:\n{invocations}"
    );
  }

  /// Characterization matrix for the post-side graphicx algebra.
  ///
  /// `apply_graphicx_transforms` works in device pixels at the effective DPI (96, the CSS inch, unless a
  /// `<?latexml DPI=?>` PI says otherwise; Perl's 100 until OD #1189). Each row is the box pdfTeX sets x 96/72.27, up to
  /// Perl's `ceil` at a sizing step and the nearest pixel at the end.
  ///
  /// Source is 200x100 px at 72 dpi (it states none), so 200.75pt x 100.375pt as pdfTeX sets it. Notes on rows:
  ///
  /// * `width=100pt` -> 133 px: 100pt = 99.6264bp, x 96/72 = 132.84, ceil. A bp is 1/72 in: Perl's `DPI/72.27`
  ///   (Util/Image.pm:223) made it 137.85 at DPI 100, 72/72.27 of the box (KNOWN_PERL_ERRORS #1142).
  /// * `width=1in` -> 96 px, the CSS inch. `width=1in` / `width=2cm` are unreachable from ordinary LaTeX —
  ///   `graphicx_sty` normalizes to pt first (`width=2cm` arrives as `width=56.9055pt`) — pinned to stay honest about
  ///   what the parser accepts.
  /// * `angle=90` swaps the box via the true rotated bounding box, which is also what `convert -rotate` writes for an
  ///   oblique angle.
  /// * The `width=137.9979pt` row is issue 498's own witness: 184 px (191 at Perl's 100 DPI and bp-as-pt).
  #[test]
  fn apply_graphicx_transforms_matrix() {
    #[rustfmt::skip]
    let matrix: &[(&str, u32, u32)] = &[
      ("",                                     267, 133), // 200.75pt x 96/72.27 = 266.67
      ("width=100pt",                          133,  67),
      ("width=100pt,keepaspectratio=true",     133,  67),
      ("scale=0.5",                            134,  67), // ceil(133.33)
      ("height=25pt,keepaspectratio=true",      67,  34),
      ("width=100pt,height=80pt",              133, 107),
      ("width=1in,keepaspectratio=true",        96,  48), // the CSS inch
      ("width=2cm",                             76,  38), // 2cm = 0.787in
      ("angle=90",                             133, 267),
      ("width=137.9979pt,keepaspectratio=true", 184,  92), // issue 498 witness
      // A negative factor reflects at the size (`\special{psfile=f.eps hscale=-100}`; was 1 px).
      ("xscale=-1",                            267, 134), // ceil(133.33), as `xscale=1`
      ("scale=-0.5",                           134,  67),
      ("viewport=50 0 100 50,clip=true",        67,  67),
      ("xscale=-1,viewport=50 0 100 50,clip=true", 67, 67),
    ];
    // Report every divergence at once: when this matrix moves it is normally
    // because a shared rule changed, and the whole delta is the signal.
    let mut deltas = Vec::new();
    for (opts, want_w, want_h) in matrix {
      let got = Graphics::apply_graphicx_transforms(200, 100, opts, 96);
      if got != (*want_w, *want_h) {
        deltas.push(format!(
          "  [{opts}] pinned ({want_w}, {want_h})  got {got:?}"
        ));
      }
    }
    assert!(
      deltas.is_empty(),
      "{} of {} pinned rows moved:\n{}",
      deltas.len(),
      matrix.len(),
      deltas.join("\n")
    );
  }

  /// One inch is 96 px whatever the source (OD #1189): a densityless PNG's 72 px (72 dpi, as pdfTeX sizes it), a 300 dpi
  /// PNG's 300 px, an SVG's `1in`, and a PNG sized `width=72.27pt`; a `<?latexml DPI="100"?>` makes it 100. Red
  /// (D4UNITS0, DPI 100 and a raster's natural size its pixel count): 72, 300, 96, 100.
  #[test]
  fn one_inch_is_96_px_whatever_the_source() {
    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    let tmp = TempDir::new("graphics_one_inch");
    // A PNG head: IHDR, then a pHYs chunk when `per_metre` is given (CRCs are not read).
    let png = |name: &str, w: u32, h: u32, per_metre: Option<u32>| {
      let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
      v.extend_from_slice(&13u32.to_be_bytes());
      v.extend_from_slice(b"IHDR");
      v.extend_from_slice(&w.to_be_bytes());
      v.extend_from_slice(&h.to_be_bytes());
      v.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
      if let Some(m) = per_metre {
        v.extend_from_slice(&9u32.to_be_bytes());
        v.extend_from_slice(b"pHYs");
        v.extend_from_slice(&m.to_be_bytes());
        v.extend_from_slice(&m.to_be_bytes());
        v.extend_from_slice(&[1, 0, 0, 0, 0]);
      }
      v.extend_from_slice(&[0u8; 16]);
      let path = tmp.join(name);
      std::fs::write(&path, v).unwrap();
      path.display().to_string()
    };
    let p72 = png("p72.png", 72, 36, None);
    let p300 = png("p300.png", 300, 150, Some(11811));
    let wide = png("wide.png", 200, 100, None);
    let svg = tmp.join("inch.svg");
    std::fs::write(
      &svg,
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="1in" height="0.5in"><rect/></svg>"#,
    )
    .unwrap();
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let sizes = |pi: &str| {
      let xml = format!(
        r#"<?xml version="1.0"?>{pi}
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="p72" candidates="{p72}" xml:id="g1"/>
  <graphics graphic="p300" candidates="{p300}" xml:id="g2"/>
  <graphics graphic="inch" candidates="{}" xml:id="g3"/>
  <graphics graphic="wide" candidates="{wide}" options="width=72.27pt,keepaspectratio=true" xml:id="g4"/>
</document>"#,
        svg.display()
      );
      let doc_opts = PostDocumentOptions {
        destination: Some(dest.display().to_string()),
        source_directory: Some(tmp.path().display().to_string()),
        ..Default::default()
      };
      let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
      let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
      let nodes = graphics.to_process(&doc);
      let doc = graphics.process(doc, nodes).unwrap().remove(0);
      doc
        .findnodes("//ltx:graphics")
        .iter()
        .map(|n| {
          format!(
            "{}x{}",
            n.get_attribute("imagewidth").unwrap_or_default(),
            n.get_attribute("imageheight").unwrap_or_default()
          )
        })
        .collect::<Vec<_>>()
    };
    assert_eq!(sizes(""), ["96x48", "96x48", "96x48", "96x48"]);
    assert_eq!(sizes(r#"<?latexml DPI="100"?>"#), [
      "100x50", "100x50", "100x50", "100x50"
    ]);
  }

  /// A resolution pdfTeX ignores as too small for the pixel count (pdftex.web:34495-34505: one inch, 226 px, or more
  /// per stated dot on either axis) is read at 72 dpi, as pdflatex sizes the box: a 300x150 PNG stating 1 dpi is
  /// 400x200 px, as is one stating 0 x 300 dpi. One stating 2 dpi, which pdfTeX believes (300/226 < 2), is a slip all the
  /// same (OD #1570).
  #[test]
  fn a_too_small_resolution_is_read_at_72_dpi() {
    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    let tmp = TempDir::new("graphics_too_small_resolution");
    // A 300x150 PNG head: IHDR, then a pHYs chunk (CRCs are not read).
    let png = |name: &str, x: u32, y: u32| {
      let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
      v.extend_from_slice(&13u32.to_be_bytes());
      v.extend_from_slice(b"IHDR");
      v.extend_from_slice(&300u32.to_be_bytes());
      v.extend_from_slice(&150u32.to_be_bytes());
      v.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
      v.extend_from_slice(&9u32.to_be_bytes());
      v.extend_from_slice(b"pHYs");
      v.extend_from_slice(&x.to_be_bytes());
      v.extend_from_slice(&y.to_be_bytes());
      v.extend_from_slice(&[1, 0, 0, 0, 0]);
      v.extend_from_slice(&[0u8; 16]);
      let path = tmp.join(name);
      std::fs::write(&path, v).unwrap();
      path.display().to_string()
    };
    let (one, zero, two) = (
      png("one.png", 39, 39),
      png("zero.png", 0, 11811),
      png("two.png", 79, 79),
    );
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="one" candidates="{one}" xml:id="g1"/>
  <graphics graphic="zero" candidates="{zero}" xml:id="g2"/>
  <graphics graphic="two" candidates="{two}" xml:id="g3"/>
</document>"#
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let doc = graphics.process(doc, nodes).unwrap().remove(0);
    let sizes: Vec<String> = doc
      .findnodes("//ltx:graphics")
      .iter()
      .map(|n| {
        format!(
          "{}x{}",
          n.get_attribute("imagewidth").unwrap_or_default(),
          n.get_attribute("imageheight").unwrap_or_default()
        )
      })
      .collect();
    assert_eq!(sizes, ["400x200", "400x200", "400x200"]);
  }

  /// A source is drawn or a raster by its content, not its name (D4UNITS review B1): a PDF or an EPS saved as `.pstex`
  /// (cond-mat0603250's xfig `loop.pstex`, 446x202 bp) is rendered at the density and its pixels read at it, so its hint
  /// is its box at 96 px/in (a 200x100 bp PDF at `scale=0.5` is 133 px, as pdflatex's 100.375pt box); a big one has its
  /// density capped as a `.pdf` has (`raster_density_for_source`: 2000 bp is 73 dpi); a 300 dpi PNG under an unknown
  /// name keeps its own density. The stub `convert` copies `<source>.render`, the pixels a real one writes at 120 dpi.
  /// Red (b8358aa0b28): ["222x112", "991x449", "2704x1352", "192x96"] (the big one at `-density 120`).
  #[test]
  #[cfg(unix)]
  fn a_drawn_source_is_read_at_its_render_density_whatever_its_name() {
    use std::os::unix::fs::PermissionsExt;

    use crate::{
      document::{PostDocument, PostDocumentOptions},
      graphics_cache::CachePolicy,
    };
    let tmp = TempDir::new("graphics_drawn_by_content");
    // A PNG head: IHDR, then a pHYs chunk when `per_metre` is given (CRCs are not read).
    let png = |w: u32, h: u32, per_metre: Option<u32>| {
      let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
      v.extend_from_slice(&13u32.to_be_bytes());
      v.extend_from_slice(b"IHDR");
      v.extend_from_slice(&w.to_be_bytes());
      v.extend_from_slice(&h.to_be_bytes());
      v.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
      if let Some(m) = per_metre {
        v.extend_from_slice(&9u32.to_be_bytes());
        v.extend_from_slice(b"pHYs");
        v.extend_from_slice(&m.to_be_bytes());
        v.extend_from_slice(&m.to_be_bytes());
        v.extend_from_slice(&[1, 0, 0, 0, 0]);
      }
      v.extend_from_slice(&[0u8; 16]);
      v
    };
    let write = |name: &str, bytes: &[u8]| {
      let path = tmp.join(name);
      std::fs::write(&path, bytes).unwrap();
      path.display().to_string()
    };
    let figx = write("figx.pstex", b"%PDF-1.4\n<< /MediaBox [0 0 200 100] >>\n");
    write("figx.pstex.render", &png(333, 167, None));
    let eps = b"%!PS-Adobe-2.0 EPSF-2.0\n%%BoundingBox: 0 0 446 202\n%%EndComments\n";
    let lp = write("loop.pstex", eps);
    write("loop.pstex.render", &png(743, 337, None));
    let big = write("big.pstex", b"%PDF-1.4\n<< /MediaBox [0 0 2000 1000] >>\n");
    write("big.pstex.render", &png(2028, 1014, None));
    let scan = write("scan.dat", &png(600, 300, Some(11811)));
    write("scan.dat.render", &png(600, 300, Some(11811)));
    let fake_convert = tmp.join("convert");
    std::fs::write(
      &fake_convert,
      "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$(dirname \"$0\")/convert.log\"\n\
       for a in \"$@\"; do s=\"$d\"; d=\"$a\"; done\ncp \"$s.render\" \"$d\"\n",
    )
    .unwrap();
    let mut perms = std::fs::metadata(&fake_convert).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&fake_convert, perms).unwrap();
    // (Ghostscript, tried first on PostScript by content, fails here: the shim is what runs)
    let fake_gs = tmp.join("gs");
    std::fs::write(&fake_gs, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&fake_gs, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = EnvGuard::acquire();
    let old_path = std::env::var("PATH").unwrap_or_default();
    env.set("PATH", &format!("{}:{}", tmp.path().display(), old_path));
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<?xml version="1.0"?>
<document xmlns="http://dlmf.nist.gov/LaTeXML" xml:id="d">
  <graphics graphic="figx.pstex" candidates="{figx}" options="scale=0.5" xml:id="g1"/>
  <graphics graphic="loop.pstex" candidates="{lp}" xml:id="g2"/>
  <graphics graphic="big.pstex" candidates="{big}" xml:id="g3"/>
  <graphics graphic="scan.dat" candidates="{scan}" xml:id="g4"/>
</document>"#
    );
    let doc_opts = PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).unwrap();
    let mut graphics = Graphics::new(None, true).with_cache_policy(CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    let doc = graphics.process(doc, nodes).unwrap().remove(0);
    let sizes: Vec<String> = doc
      .findnodes("//ltx:graphics")
      .iter()
      .map(|n| {
        format!(
          "{}x{}",
          n.get_attribute("imagewidth").unwrap_or_default(),
          n.get_attribute("imageheight").unwrap_or_default()
        )
      })
      .collect();
    // 333 px at 120 dpi shown at 96, halved: ceil(133.2); 743x337 at 120 is 594x270 (the box: 595x269); 2028 px at
    // 73 dpi is 2667x1333 (the box: 2000 bp, 2667x1333); 600 px at 300 dpi is 192.
    assert_eq!(sizes, ["134x67", "594x270", "2667x1333", "192x96"]);
    let log = std::fs::read_to_string(tmp.join("convert.log")).unwrap_or_default();
    let density_of = |name: &str| {
      let line = log.lines().find(|l| l.contains(name)).unwrap_or_default();
      line
        .split("-density ")
        .nth(1)
        .and_then(|r| r.split(' ').next())
        .map(str::to_string)
    };
    assert_eq!(
      ["figx", "loop", "big"].map(density_of),
      [
        Some("120".to_string()),
        Some("120".to_string()),
        Some("73".to_string())
      ],
      "{log}"
    );
  }

  /// brucemiller/LaTeXML#2392: a graphics `<img>` carries width/height that
  /// give the *requested* aspect ratio (from `\includegraphics`). The flex
  /// subfigure CSS caps `max-width`, which changes the width but not the
  /// height, so a square picture renders as a vertical ellipsoid. `set_graphic_src`
  /// now also emits an explicit `aspect-ratio:W/H` in `cssstyle`, so a width-only
  /// CSS cap (paired with `height:auto`) preserves the requested ratio — and the
  /// *requested* ratio, not the file's, per Bruce Miller's requirement in the
  /// thread. Beyond Perl 0.8.8, which emits no aspect-ratio (OXIDIZED_DESIGN #139).
  #[test]
  fn set_graphic_src_emits_requested_aspect_ratio_2392() {
    let doc = libxml::tree::Document::new().unwrap();
    for (w, h, bucket) in [
      (200u32, 100u32, "ltx_img_landscape"),
      (476, 476, "ltx_img_square"),
    ] {
      let mut node = Node::new("graphics", None, &doc).unwrap();
      Graphics::set_graphic_src(&mut node, "fig.png", Some(w), Some(h));
      let style = node.get_attribute("cssstyle").unwrap_or_default();
      assert!(
        style.contains(&format!("aspect-ratio:{w}/{h}")),
        "expected the requested aspect-ratio {w}/{h} in cssstyle, got {style:?}"
      );
      assert!(
        node
          .get_attribute("class")
          .unwrap_or_default()
          .contains(bucket)
      );
    }
  }

  /// The #2392 fix is two coupled halves: the emitted `aspect-ratio` (guarded
  /// above) and `height:auto` on flex/minipage images, so that ratio governs
  /// when the `flex_size` `max-width` caps the width. Guard the CSS half — the
  /// embedded `LaTeXML.css` — so removing it can't silently re-introduce the
  /// distortion while the emission test stays green.
  #[test]
  fn flex_graphics_css_frees_height_for_aspect_ratio_2392() {
    let css = include_str!("../resources/CSS/LaTeXML.css");
    assert!(
      css.contains(
        ".ltx_flex_figure .ltx_graphics:where(:not(.ltx_transformed_inner *)) { height: auto !important; }"
      ),
      "the flex-graphics height:auto companion to #2392's aspect-ratio is missing from LaTeXML.css"
    );
  }

  /// Which reader a source reaches, and what it can measure. EPS answers
  /// `None` here: the post raster reader is the `imagesize` crate, which has no
  /// PostScript support, so an EPS is never sized on the trivial-copy path — it
  /// always goes through `Plan::Convert` and is measured from the produced PNG.
  #[test]
  fn read_source_dimensions_dispatch_matrix() {
    let tmp = TempDir::new("post_dispatch");
    let svg = tmp.join("a.svg");
    std::fs::write(&svg, r#"<svg viewBox="0 0 200 100"><rect/></svg>"#).unwrap();
    let svg_upper = tmp.join("B.SVG");
    std::fs::write(&svg_upper, r#"<svg viewBox="0 0 60 40"><rect/></svg>"#).unwrap();
    let png = tmp.join("c.png");
    std::fs::write(&png, ONE_PIXEL_PNG).unwrap();
    let eps = tmp.join("d.eps");
    std::fs::write(
      &eps,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\n",
    )
    .unwrap();

    let dims = |p: &Path| Graphics::read_source_dimensions(p.to_str().unwrap());
    assert_eq!(dims(&svg), Some((200, 100)), "svg via viewBox");
    assert_eq!(
      dims(&svg_upper),
      Some((60, 40)),
      "extension match is case-insensitive"
    );
    assert_eq!(dims(&png), Some((1, 1)), "png via imagesize");
    assert_eq!(dims(&eps), None, "EPS is unmeasurable here, by design");
  }

  /// The three `%%BoundingBox` shapes the PS reader accepts. Values are bp; the
  /// two-value form returns the extent, the full form the raw corners.
  #[test]
  fn postscript_bounding_box_forms() {
    let tmp = TempDir::new("post_psbbox");
    let offset = tmp.join("o.eps");
    std::fs::write(
      &offset,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 10 20 210 120\n",
    )
    .unwrap();
    assert_eq!(
      read_postscript_bounding_box(offset.to_str().unwrap()),
      Some((200.0, 100.0)),
      "extent, not corners"
    );
    assert_eq!(
      read_postscript_bounding_box_full(offset.to_str().unwrap()),
      Some((10.0, 20.0, 200.0, 100.0)),
      "full form is (llx, lly, width, height) — NOT (llx,lly,urx,ury)"
    );
    // The deferred `(atend)` form: the real numbers appear later in the file.
    let atend = tmp.join("a.eps");
    std::fs::write(
      &atend,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: (atend)\nstuff\n%%BoundingBox: 0 0 300 150\n",
    )
    .unwrap();
    assert_eq!(
      read_postscript_bounding_box(atend.to_str().unwrap()),
      Some((300.0, 150.0))
    );
  }

  /// Rasterization density is a *quality* knob, independent of the sizing DPI:
  /// `DEFAULT_RASTER_DENSITY` (120) unless the source's own box is large enough
  /// that rendering at 120 would exceed `MAX_RASTER_DIMENSION_PX`.
  #[test]
  fn raster_density_is_capped_by_source_box_size() {
    let tmp = TempDir::new("post_density");
    let small = tmp.join("s.eps");
    std::fs::write(
      &small,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\n",
    )
    .unwrap();
    assert_eq!(
      Graphics::raster_density_for_source(small.to_str().unwrap(), None),
      120
    );

    let pdf = tmp.join("s.pdf");
    std::fs::write(&pdf, "%PDF-1.4\n<< /MediaBox [0 0 200 100] >>\n").unwrap();
    assert_eq!(
      Graphics::raster_density_for_source(pdf.to_str().unwrap(), None),
      120
    );

    // No measurable box (a raster source) — the default stands.
    let png = tmp.join("s.png");
    std::fs::write(&png, ONE_PIXEL_PNG).unwrap();
    assert_eq!(
      Graphics::raster_density_for_source(png.to_str().unwrap(), None),
      120
    );

    // A 2000bp-wide source at 120 dpi would be 3333 px, over the 2048 cap, so
    // the density drops to floor(2048 * 72 / 2000) = 73.
    let big = tmp.join("b.eps");
    std::fs::write(
      &big,
      "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 2000 1000\n",
    )
    .unwrap();
    assert_eq!(
      Graphics::raster_density_for_source(big.to_str().unwrap(), None),
      73
    );
  }

  /// Smallest valid PNG: 1×1, 8-bit RGB. `imagesize` reads its IHDR, so the
  /// sizing half of `Plan::Copy` succeeds and no `expected:image` warn fires.
  const ONE_PIXEL_PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, // signature
    0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D', b'R', // IHDR length + type
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1 × 1
    0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53, 0xde, // bit depth/colour + CRC
    0x00, 0x00, 0x00, 0x0c, b'I', b'D', b'A', b'T', // IDAT length + type
    0x08, 0xd7, 0x63, 0xf8, 0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d,
    0xb0, // deflate stream + CRC
    0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82,
  ];

  /// A post-processing diagnostic raised on a WORKER THREAD must reach the MAIN
  /// thread's bound log AND register in the main `REPORT` status counters — both
  /// `LOG_BUFFER` and `REPORT` are per-thread, so a worker's `Error!`
  /// would otherwise be lost from cortex.log and from `status_code`. This
  /// exercises the exact "thread join + fold" the graphics pool uses: each
  /// worker returns its [`CapturedDiagnostics`] from `logger::capture`, and the
  /// main thread folds them in via `replay_captured` after join — no shared
  /// writeable state, no lock, no env mutation. (Companion: the real pipeline is
  /// validated end-to-end by converting a document with an unconvertible image;
  /// see docs and the manual `--preload`/`--dest` smoke.)
  #[test]
  fn worker_diagnostics_fold_into_main_thread_on_join() {
    // The `log` macros are inert until a logger + level are installed (the
    // CLI/cortex do this at startup). `init` is process-global + idempotent
    // across tests; force the level since `init` skips it if already installed.
    let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
    log::set_max_level(log::LevelFilter::Info);

    latexml_core::util::logger::bind_log();
    let before = latexml_core::common::error::snapshot_report_counts();

    // Two workers, each emitting a post Error! under capture (so the diagnostic
    // lands in the worker's own thread-local buffer + REPORT), returning their
    // CapturedDiagnostics on join — exactly the graphics pool's pattern.
    let captured: Vec<latexml_core::util::logger::CapturedDiagnostics> = std::thread::scope(|s| {
      (0..2)
        .map(|i| {
          s.spawn(move || {
            latexml_core::util::logger::capture(|| {
              Error!(
                "imageprocessing",
                "failed_to_convert",
                "Graphics: Failed to convert {} to {}",
                format!("w{i}.pdf"),
                format!("w{i}.png")
              );
            })
            .1
          })
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|h| h.join().unwrap())
        .collect()
    });

    // Fold the per-worker diagnostics into the main thread.
    for diags in captured {
      latexml_core::util::logger::replay_captured(diags);
    }

    let after = latexml_core::common::error::snapshot_report_counts();
    let log = latexml_core::util::logger::flush_log();

    assert!(
      log.contains("imageprocessing:failed_to_convert") && log.contains("Failed to convert"),
      "worker Error! must reach the main-thread log; got: {log:?}"
    );
    assert_eq!(
      log
        .matches("Error:imageprocessing:failed_to_convert")
        .count(),
      2,
      "{log}"
    );
    assert_eq!(
      after.error,
      before.error + 2,
      "both workers' Error! must increment the main REPORT error count via the fold"
    );
  }

  /// `produced_output` is the guard that turns a `convert`/`gs` exit-0-but-no-file
  /// into a reported failure: a usable conversion is a non-empty file, not just a
  /// clean exit. Missing OR empty (0-byte) => not output.
  #[test]
  fn produced_output_requires_a_nonempty_file() {
    let tmp = std::env::temp_dir().join(format!("latexml_produced_{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let missing = tmp.join("missing.png");
    let empty = tmp.join("empty.png");
    let real = tmp.join("real.png");
    std::fs::write(&empty, b"").unwrap();
    std::fs::write(&real, b"\x89PNG").unwrap();
    assert!(
      !Graphics::produced_output(&missing.to_string_lossy()),
      "a missing file is not usable output"
    );
    assert!(
      !Graphics::produced_output(&empty.to_string_lossy()),
      "a 0-byte file is not usable output (would render as a broken image)"
    );
    assert!(
      Graphics::produced_output(&real.to_string_lossy()),
      "a non-empty file is usable output"
    );
    std::fs::remove_dir_all(&tmp).ok();
  }

  /// A converter that fails must leave its stderr in the thread-local diagnostic,
  /// so the failed_to_convert Error can name WHY (e.g. gs `/undefinedfilename`).
  #[test]
  fn run_with_timeout_captures_stderr_into_diag() {
    take_converter_diag(); // clear
    let (cmd, prog) = spawn_stderr_fail();
    let status = Graphics::run_with_timeout(cmd, std::time::Duration::from_secs(5));
    assert!(
      status.map(|s| !s.success()).unwrap_or(false),
      "command should report failure"
    );
    let diag = take_converter_diag().expect("a diagnostic must be recorded");
    assert!(
      diag.contains("boom on stderr") && diag.contains(prog),
      "diag should name the program + its stderr; got: {diag}"
    );
  }

  /// A converter that can't be spawned (not installed / not on PATH — e.g. `gs`
  /// missing in a minimal image) must record a "could not start" diagnostic.
  #[test]
  fn run_with_timeout_records_spawn_failure() {
    take_converter_diag();
    let cmd = std::process::Command::new("definitely_not_a_real_binary_xyz_123");
    let status = Graphics::run_with_timeout(cmd, std::time::Duration::from_secs(5));
    assert_eq!(status, Err(NoImage::NotStarted));
    let diag = take_converter_diag().expect("a spawn diagnostic must be recorded");
    assert!(
      diag.contains("could not start") && diag.contains("definitely_not_a_real_binary_xyz_123"),
      "diag should name the missing tool; got: {diag}"
    );
  }

  /// Every graphics/image tool the cascade shells out to maps to an install
  /// hint that names the OS package, so a missing-dependency diagnostic is
  /// self-fixing; an unknown program yields no hint.
  #[test]
  fn missing_tool_hint_names_packages() {
    assert!(missing_tool_hint("mutool").unwrap().contains("mupdf-tools"));
    assert!(
      missing_tool_hint("pdftocairo")
        .unwrap()
        .contains("poppler-utils")
    );
    assert!(missing_tool_hint("gs").unwrap().contains("ghostscript"));
    assert!(
      missing_tool_hint("convert")
        .unwrap()
        .contains("imagemagick")
    );
    assert!(missing_tool_hint("dvisvgm").unwrap().contains("dvisvgm"));
    assert!(missing_tool_hint("dvipng").unwrap().contains("dvipng"));
    assert!(missing_tool_hint("kpsewhich").unwrap().contains("TeX Live"));
    assert!(missing_tool_hint("some_unknown_tool").is_none());
  }

  /// What an SVG draws, in order: each `<image>` as `image WxH <media type>` and each glyph or
  /// path as `glyph`/`path`, resolving `<use>` through its `xlink:href` (mutool draws the image
  /// inline, pdftocairo through a `<use>` of a `<defs>` entry; both draw glyphs as `<use>`).
  fn svg_drawn_shape(svg: &str) -> Vec<String> {
    const XLINK: &str = "http://www.w3.org/1999/xlink";
    fn index(node: &Node, ids: &mut HashMap<String, Node>) {
      if let Some(id) = node.get_property("id") {
        ids.insert(id, node.clone());
      }
      for child in node.get_child_elements() {
        index(&child, ids);
      }
    }
    fn image(node: &Node) -> String {
      let href = node.get_property_ns("href", XLINK).unwrap_or_default();
      let media = href
        .strip_prefix("data:")
        .and_then(|rest| rest.split(';').next())
        .unwrap_or("external");
      format!(
        "image {}x{} {media}",
        node.get_property("width").unwrap_or_default(),
        node.get_property("height").unwrap_or_default()
      )
    }
    fn walk(node: &Node, ids: &HashMap<String, Node>, out: &mut Vec<String>) {
      for child in node.get_child_elements() {
        match child.get_name().as_str() {
          "defs" | "clipPath" | "mask" => {},
          "image" => out.push(image(&child)),
          "path" => out.push("path".to_string()),
          "use" => {
            let target = child.get_property_ns("href", XLINK).unwrap_or_default();
            match ids.get(target.trim_start_matches('#')) {
              Some(def) if def.get_name() == "image" => out.push(image(def)),
              Some(_) => out.push("glyph".to_string()),
              None => out.push(format!("dangling {target}")),
            }
          },
          _ => walk(&child, ids, out),
        }
      }
    }
    let doc = libxml::parser::Parser::default()
      .parse_string(svg)
      .expect("SVG parses");
    let root = doc.get_root_element().expect("SVG root");
    assert_eq!(root.get_name(), "svg");
    let mut ids = HashMap::default();
    index(&root, &mut ids);
    let mut out = Vec::new();
    walk(&root, &ids, &mut out);
    out
  }

  /// Whether `tool` spawns. A missing one is a visible SKIP, or a failure where
  /// `LATEXML_SVG_TESTS` is set (CI installs both converters).
  fn svg_tool_or_skip(tool: &str, test: &str) -> bool {
    // Spawning is the signal, not the exit status: both tools exit non-zero on `--version`.
    let found = std::process::Command::new(tool)
      .arg("--version")
      .output()
      .is_ok();
    if !found {
      assert!(
        std::env::var_os("LATEXML_SVG_TESTS").is_none(),
        "LATEXML_SVG_TESTS is set but {tool} is not on PATH ({test})"
      );
      latexml_core::util::test_skip::skip_this(&format!("{tool}: not on PATH"));
    }
    found
  }

  /// The decision of OD #1034 on hand-written SVG: an image drawn larger than its pixels on any
  /// placement (inline, nested `<g>`, through `<use>` or a soft mask), or drawn in a way it does
  /// not read, sends the figure to the PNG path. Scales in user units (bp) per pixel.
  #[test]
  fn svg_enlarged_raster_reads_every_placement() {
    // A 4×4 PNG (`tests/fixtures/tile.png`).
    const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAAEAQMAAACTPww9AAAABlBMVEXgQCAtZLS26lm/AAAADklEQVQI12MoYPgAhA8AC3gDMY2nLXUAAAAASUVORK5CYII=";
    // A 1×1 PNG.
    const PIXEL: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
    let img = |attrs: &str| format!(r#"<image{attrs} width="4" height="4" xlink:href="{PNG}"/>"#);
    let enlarged = |scale: Option<f64>| Some(EnlargedRaster { pixels: Some((4, 4)), scale });
    let rows: Vec<(String, Option<EnlargedRaster>)> = vec![
      ("<path d=\"M0 0h1\"/>".into(), None),
      (
        format!(r#"<g transform="matrix(7,0,0,7,1,1)">{}</g>"#, img("")),
        enlarged(Some(7.0)),
      ),
      (
        format!(r#"<g transform="matrix(.5,0,0,.5,1,1)">{}</g>"#, img("")),
        None,
      ),
      (
        format!(
          r#"<g transform="matrix(1.005,0,0,1.005,0,0)">{}</g>"#,
          img("")
        ),
        None,
      ),
      (
        format!(r#"<g transform="scale(.5,2)">{}</g>"#, img("")),
        enlarged(Some(2.0)),
      ),
      (
        format!(
          r#"<g transform="scale(2)"><g transform="translate(3 4) scale(.25)">{}</g></g>"#,
          img("")
        ),
        None,
      ),
      (
        format!(
          r#"<g transform="scale(2)"><g transform="scale(.75)">{}</g></g>"#,
          img("")
        ),
        enlarged(Some(1.5)),
      ),
      (
        format!(
          r##"<defs>{}</defs><use xlink:href="#a" transform="matrix(.5, 0, 0, .5, 50, 1)"/>"##,
          img(r#" id="a""#)
        ),
        None,
      ),
      (
        format!(
          r##"<defs>{}</defs><use xlink:href="#a" transform="scale(.5)"/><use xlink:href="#a" transform="scale(7)"/>"##,
          img(r#" id="a""#)
        ),
        enlarged(Some(7.0)),
      ),
      (
        format!(
          r##"<defs><mask id="m"><g transform="scale(.5)">{}</g></mask></defs><g mask="url(#m)"><g transform="scale(.5)">{}</g></g>"##,
          img(""),
          img("")
        ),
        None,
      ),
      (
        format!(
          r##"<defs><mask id="m"><g transform="scale(7)">{}</g></mask></defs><g mask="url(#m)"><g transform="scale(.5)">{}</g></g>"##,
          img(""),
          img("")
        ),
        enlarged(Some(7.0)),
      ),
      (
        format!(
          r##"<defs><mask id="m" maskContentUnits="objectBoundingBox">{}</mask></defs><g mask="url(#m)"/>"##,
          img("")
        ),
        enlarged(None),
      ),
      (
        format!(
          r##"<defs><pattern id="p">{}</pattern></defs><path fill="url(#p)" d="M0 0h1"/>"##,
          img("")
        ),
        enlarged(None),
      ),
      (
        format!(
          r##"<defs><symbol id="s" viewBox="0 0 1 1">{}</symbol></defs><use xlink:href="#s"/>"##,
          img("")
        ),
        enlarged(None),
      ),
      (
        format!(r#"<g transform="skewX(10)">{}</g>"#, img("")),
        enlarged(None),
      ),
      (
        r#"<image width="4" height="4" xlink:href="data:image/png;base64,AAAA"/>"#.into(),
        Some(EnlargedRaster { pixels: None, scale: None }),
      ),
      // A 1×1 raster cannot blur (DG 2026-11-14): drawn at 500 bp per pixel, and under a skew, it keeps the SVG.
      (
        format!(r#"<image width="500" height="500" xlink:href="{PIXEL}"/>"#),
        None,
      ),
      (
        format!(
          r#"<g transform="skewX(10)"><image width="9" height="9" xlink:href="{PIXEL}"/></g>"#
        ),
        None,
      ),
    ];
    for (body, expected) in rows {
      let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 90 30">{body}</svg>"#
      );
      assert_eq!(svg_enlarged_raster(&svg), expected, "{body}");
    }
  }

  /// A small PDF figure carrying a raster AND vector text takes the vector-SVG path under the
  /// auto default (after PR 816), its label five vector glyphs and its 64×64 raster drawn at
  /// 48 bp; the same figure with a 4×4 tile drawn at 1 cm takes the PNG path (DG 2026-11-14:
  /// a browser would blur what the PDF shows in pixel blocks). Each converter, then the
  /// pipeline. Fixtures: `tests/fixtures/{native,mixed}_raster_vector.tex`.
  #[test]
  fn small_raster_pdf_keeps_vector_labels_unless_enlarged() {
    let fixture = |name: &str| format!("{}/tests/fixtures/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    let expected = [
      "image 64x64 image/png",
      "glyph",
      "glyph",
      "glyph",
      "glyph",
      "glyph",
    ];
    let tmp = TempDir::new("small_raster_pdf");
    type Converter = fn(&str, &str, Option<u32>) -> bool;
    let converters: [(&str, Converter); 2] = [
      ("mutool", Graphics::convert_image_svg_mutool),
      ("pdftocairo", Graphics::convert_image_svg_pdftocairo),
    ];
    let mut any = false;
    for (tool, convert) in converters {
      if !svg_tool_or_skip(tool, "small_raster_pdf") {
        continue;
      }
      any = true;
      let native = tmp.join(&format!("{tool}_native.svg"));
      let native = native.to_str().unwrap();
      assert!(
        convert(&fixture("native_raster_vector"), native, None),
        "{tool} converts"
      );
      let svg = std::fs::read_to_string(native).unwrap();
      assert_eq!(svg_drawn_shape(&svg), expected, "{tool}");
      assert_eq!(svg_enlarged_raster(&svg), None, "{tool}");
      let tile = tmp.join(&format!("{tool}_tile.svg"));
      let tile = tile.to_str().unwrap();
      assert!(
        convert(&fixture("mixed_raster_vector"), tile, None),
        "{tool} converts"
      );
      let decision = svg_enlarged_raster(&std::fs::read_to_string(tile).unwrap());
      // 1 cm over 4 pixels: 7.09 bp per pixel in mutool, 6.95 in pdftocairo (2 % smaller).
      let scale = decision.as_ref().and_then(|d| d.scale).unwrap_or_default();
      assert!(
        decision.as_ref().is_some_and(|d| d.pixels == Some((4, 4))) && (6.9..7.1).contains(&scale),
        "{tool}: {decision:?}"
      );
    }
    if !any {
      return;
    }
    let pipeline = |name: &str| {
      let dir = tmp.join(name);
      std::fs::create_dir_all(&dir).unwrap();
      let src = dir.join(format!("{name}.pdf"));
      std::fs::copy(fixture(name), &src).unwrap();
      let xml = format!(
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><graphics graphic="{name}.pdf" candidates="{}"/></document>"#,
        src.display()
      );
      let doc_opts = crate::document::PostDocumentOptions {
        destination: Some(dir.join("out.html").display().to_string()),
        source_directory: Some(dir.display().to_string()),
        ..Default::default()
      };
      let doc = PostDocument::new_from_string(&xml, doc_opts).expect("parse");
      let mut graphics =
        Graphics::new(None, true).with_cache_policy(crate::graphics_cache::CachePolicy::Bypass);
      let nodes = graphics.to_process(&doc);
      assert_eq!(nodes.len(), 1);
      let out = graphics.process(doc, nodes).expect("graphics process")[0].to_xml_string();
      (out, dir)
    };
    let (out, dir) = pipeline("native_raster_vector");
    assert!(
      out.contains(r#" imagesrc="native_raster_vector.svg" "#),
      "{out}"
    );
    let svg = std::fs::read_to_string(dir.join("native_raster_vector.svg")).unwrap();
    assert_eq!(svg_drawn_shape(&svg), expected);
    // The enlarged tile's SVG is dropped whatever the PNG path can do; main's PNG path rasterizes the PDF
    // through Ghostscript (not ImageMagick), which a minimal CI image may lack.
    let raster = std::process::Command::new(gs_program())
      .arg("--version")
      .output()
      .is_ok_and(|o| o.status.success());
    let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
    log::set_max_level(log::LevelFilter::Info);
    latexml_core::util::logger::bind_log();
    let before = latexml_core::common::error::snapshot_report_counts();
    let (out, dir) = pipeline("mixed_raster_vector");
    let after = latexml_core::common::error::snapshot_report_counts();
    assert!(
      !out.contains(r#" imagesrc="mixed_raster_vector.svg" "#),
      "{out}"
    );
    assert!(!dir.join("mixed_raster_vector.svg").exists());
    if raster {
      assert!(
        out.contains(r#" imagesrc="mixed_raster_vector.png" "#),
        "{out}"
      );
      assert_eq!(after.error, before.error, "{out}");
    } else {
      latexml_core::util::test_skip::skip_this(&format!(
        "the PNG output check: {} not on PATH (the SVG drop is still checked)",
        gs_program()
      ));
    }
  }

  /// The JPEG component count comes from the first frame header the marker walk reaches: an APPn
  /// payload that spells a SOF2 of 4 components, a DHT (`C4`, not a frame) and `0xFF` fill bytes
  /// are stepped over; a header cut short, a scan first or no SOI reads nothing. The SVG scan finds
  /// the 4-component JPEG among base64 `data:` URIs only (1611.08097, ar5iv issue 361).
  #[test]
  fn jpeg_components_walks_the_marker_segments() {
    let jpeg = |head: &[u8], components: u8| {
      let mut bytes = vec![0xFF, 0xD8];
      bytes.extend_from_slice(head);
      bytes.extend_from_slice(b"\xFF\xEE\x00\x0EAdobe\x00\x64\x00\x00\x00\x00\x02");
      bytes.extend_from_slice(b"\xFF\xE1\x00\x0E\xFF\xC2\x00\x11\x08\x00\x10\x00\x10\x04\xFF\xDA");
      bytes.extend_from_slice(b"\xFF\xC4\x00\x03\xAA\xFF\xFF\xFF\xC0");
      bytes.extend_from_slice(&[0, 8 + 3 * components, 8, 0, 0x50, 0, 0x78, components]);
      bytes
    };
    assert_eq!(jpeg_components(&jpeg(b"", 3)), Some(3));
    assert_eq!(jpeg_components(&jpeg(b"", 4)), Some(4));
    assert_eq!(jpeg_components(&jpeg(b"\xFF\x01\xFF\xD3", 1)), Some(1));
    let whole = jpeg(b"", 4);
    assert_eq!(jpeg_components(&whole[..whole.len() - 1]), None);
    assert_eq!(jpeg_components(&whole[2..]), None);
    assert_eq!(
      jpeg_components(&jpeg(b"\xFF\xDA\x00\x02", 4)),
      None,
      "a scan before any frame"
    );
    // The same headers as base64 (whitespace inside is skipped, as mutool breaks its lines).
    const RGB: &str =
      "/9j/7gAOQWRvYmUAZAAAAAAC/+EADv/CABEIABAAEAT/2v/EAAOq////wAARCABQAHgDAAAAAAAAAAAA";
    const CMYK: &str =
      "/9j/7gAOQWRvYmUAZAAAAAAC/+EADv/CABEIABAAEAT/2v/E\nAAOq////wAAUCABQAHgEAAAAAAAAAAAAAAAA";
    let svg = |uri: &str| format!(r#"<svg><image width="9" height="9" xlink:href="{uri}"/></svg>"#);
    let rows = [
      (format!("data:image/jpeg;base64,{CMYK}"), true),
      (format!("data:image/JPEG;base64,\n{CMYK}"), true),
      (format!("data:image/jpeg;base64,{RGB}"), false),
      (format!("data:image/png;base64,{CMYK}"), false),
      (format!("data:image/jpeg,{CMYK}"), false),
      (
        format!(
          "data:image/jpeg;base64,{RGB}\"/><image xlink:href=\"data:image/jpeg;base64,{CMYK}"
        ),
        true,
      ),
    ];
    for (uri, cmyk) in rows {
      assert_eq!(svg_has_cmyk_jpeg(&svg(&uri)), cmyk, "{uri}");
    }
    // A 5000-byte APP15 puts a 4-component SOF2 past the 4096-byte prefix: the full decode finds it.
    let mut big = vec![0xFF, 0xD8, 0xFF, 0xEF, 0x13, 0x88];
    big.resize(4 + 5000, 0x5A);
    big.extend_from_slice(b"\xFF\xC2\x00\x14\x08\x00\x50\x00\x78\x04");
    big.extend_from_slice(&[1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1, 4, 0x11, 1, 0xFF, 0xDA]);
    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let encoded: String = big
      .chunks(3)
      .flat_map(|c| {
        let n = c
          .iter()
          .enumerate()
          .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        (0..=c.len()).map(move |i| B64[(n >> (18 - 6 * i) & 63) as usize] as char)
      })
      .collect();
    assert_eq!(base64_prefix(&encoded, usize::MAX), big);
    assert_eq!(jpeg_components(&base64_prefix(&encoded, 4096)), None);
    assert!(svg_has_cmyk_jpeg(&svg(&format!(
      "data:image/jpeg;base64,{encoded}"
    ))));
  }

  /// A PDF figure holding a CMYK JPEG, written the Illustrator way (no `/Decode`, Adobe APP14) or
  /// by pdfTeX (`/Decode [1 0 1 0 1 0 1 0]`), leaves the SVG path with no 4-component JPEG and an
  /// RGB PNG in its place (pdftocairo's render): mutool 1.27 writes it as plain CMYK a browser
  /// paints inverted (1611.08097, ar5iv issue 361; OD #1034). An RGB JPEG keeps mutool's render
  /// byte for byte. With pdftocairo failing, mutool's render is refused and the figure takes the
  /// PNG path with one Info. Fixtures: `tests/fixtures/{cmyk,rgb}_jpeg_pdftex.tex`,
  /// `cmyk_jpeg_adobe.pdf`.
  #[cfg(unix)]
  #[test]
  fn cmyk_jpeg_pdf_svg_carries_no_cmyk_jpeg() {
    let fixture = |name: &str| format!("{}/tests/fixtures/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    if !(svg_tool_or_skip("mutool", "cmyk_jpeg_pdf")
      && svg_tool_or_skip("pdftocairo", "cmyk_jpeg_pdf"))
    {
      return;
    }
    let tmp = TempDir::new("cmyk_jpeg_pdf");
    let render = |name: &str, convert: fn(&str, &str, Option<u32>) -> bool, tag: &str| {
      let dest = tmp.join(&format!("{name}.{tag}.svg"));
      assert!(
        convert(&fixture(name), dest.to_str().unwrap(), None),
        "{name} {tag}"
      );
      std::fs::read_to_string(&dest).unwrap()
    };
    for name in ["cmyk_jpeg_adobe", "cmyk_jpeg_pdftex"] {
      let svg = render(name, Graphics::convert_image_svg, "svg");
      assert!(!svg_has_cmyk_jpeg(&svg), "{name}: {svg:.300}");
      assert!(svg.contains("data:image/png;base64,"), "{name}: {svg:.300}");
    }
    assert_eq!(
      render("rgb_jpeg_pdftex", Graphics::convert_image_svg, "svg"),
      render(
        "rgb_jpeg_pdftex",
        Graphics::convert_image_svg_mutool,
        "mutool"
      ),
      "an RGB JPEG keeps mutool's render"
    );
    let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
    log::set_max_level(log::LevelFilter::Info);
    latexml_core::util::logger::bind_log();
    let pipeline = |name: &str, dir: &str| {
      let dir = tmp.join(dir);
      std::fs::create_dir_all(&dir).unwrap();
      let src = dir.join(format!("{name}.pdf"));
      std::fs::copy(fixture(name), &src).unwrap();
      let xml = format!(
        r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><graphics graphic="{name}.pdf" candidates="{}"/></document>"#,
        src.display()
      );
      let doc_opts = crate::document::PostDocumentOptions {
        destination: Some(dir.join("out.html").display().to_string()),
        source_directory: Some(dir.display().to_string()),
        ..Default::default()
      };
      let doc = PostDocument::new_from_string(&xml, doc_opts).expect("parse");
      let mut graphics =
        Graphics::new(None, true).with_cache_policy(crate::graphics_cache::CachePolicy::Bypass);
      let nodes = graphics.to_process(&doc);
      assert_eq!(nodes.len(), 1);
      let before = latexml_core::common::error::snapshot_report_counts();
      let out = graphics.process(doc, nodes).expect("graphics process")[0].to_xml_string();
      let after = latexml_core::common::error::snapshot_report_counts();
      assert_eq!(
        (after.error, after.warning),
        (before.error, before.warning),
        "{out}"
      );
      (out, dir, after.info - before.info)
    };
    let (out, dir, cairo_infos) = pipeline("cmyk_jpeg_pdftex", "cairo");
    assert!(
      out.contains(r#" imagesrc="cmyk_jpeg_pdftex.svg" "#),
      "{out}"
    );
    let svg = std::fs::read_to_string(dir.join("cmyk_jpeg_pdftex.svg")).unwrap();
    assert!(!svg_has_cmyk_jpeg(&svg) && svg.contains("data:image/png;base64,"));
    // The refusal below is of a CMYK JPEG in mutool's own render; mutool 1.25 writes the image as a PNG.
    if !svg_has_cmyk_jpeg(&render(
      "cmyk_jpeg_adobe",
      Graphics::convert_image_svg_mutool,
      "mutool",
    )) {
      latexml_core::util::test_skip::skip_this("in part: this mutool keeps no CMYK JPEG");
      return;
    }
    // A pdftocairo that fails, first on PATH.
    use std::os::unix::fs::PermissionsExt;
    let bin = tmp.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let fake = bin.join("pdftocairo");
    std::fs::write(&fake, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let old_path = std::env::var("PATH").unwrap_or_default();
    let mut env = EnvGuard::acquire();
    env.set("PATH", &format!("{}:{}", bin.display(), old_path));
    let (out, dir, infos) = pipeline("cmyk_jpeg_adobe", "nocairo");
    drop(env);
    assert!(
      !out.contains(r#" imagesrc="cmyk_jpeg_adobe.svg" "#),
      "{out}"
    );
    assert!(!dir.join("cmyk_jpeg_adobe.svg").exists());
    // The refusal's Info, beside the "to process" one both runs log.
    assert_eq!(infos, cairo_infos + 1, "{out}");
    let raster = std::process::Command::new(gs_program())
      .arg("--version")
      .output()
      .is_ok_and(|o| o.status.success());
    if raster {
      assert!(out.contains(r#" imagesrc="cmyk_jpeg_adobe.png" "#), "{out}");
    } else {
      latexml_core::util::test_skip::skip_this(&format!(
        "the PNG output check: {} not on PATH",
        gs_program()
      ));
    }
  }

  /// A CMYK figure redrawn by pdftocairo has the size of an RGB figure mutool draws, which is TeX's: 120x80 bp is 160x107
  /// px, `scale=0.5` 80x54 (OD #1034).
  #[cfg(unix)]
  #[test]
  fn a_redrawn_cmyk_render_has_texs_size() {
    if !(svg_tool_or_skip("mutool", "a_redrawn_cmyk_render")
      && svg_tool_or_skip("pdftocairo", "a_redrawn_cmyk_render"))
    {
      return;
    }
    let tmp = TempDir::new("cmyk_redraw_size");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for name in ["cmyk_jpeg_adobe.pdf", "rgb_jpeg_pdftex.pdf"] {
      std::fs::copy(fixtures.join(name), tmp.join(name)).unwrap();
    }
    // Both pages are 120x80 bp.
    let rows = [
      ("natural", "cmyk_jpeg_adobe.pdf", ""),
      ("half", "cmyk_jpeg_adobe.pdf", "scale=0.5"),
      ("double", "cmyk_jpeg_adobe.pdf", "scale=2"),
      ("rgb", "rgb_jpeg_pdftex.pdf", "scale=0.5"),
    ];
    let dest = tmp.join("out").join("out.html");
    let got = sized_render_rows("a_redrawn_cmyk_render", tmp.path(), &dest, &rows).unwrap();
    let want = [
      "cmyk_jpeg_adobe.svg 160x107 | cmyk_jpeg_adobe.svg 120ptx80pt viewBox=0 0 120 80 par=",
      "x1.svg 80x54 | x1.svg 80x54 viewBox=0 0 120 80 par=",
      "x2.svg 320x214 | x2.svg 320x214 viewBox=0 0 120 80 par=",
      "rgb_jpeg_pdftex.svg 80x54 | rgb_jpeg_pdftex.svg 80x54 viewBox=0 0 120 80 par=",
    ]
    .map(|row| (row.to_string(), true));
    assert_eq!(got, want);
  }

  /// A sibling page-render worker writes and removes the same `fig.svg` (`render_workers`): a
  /// destination missing or half-written when this job looks at it must never switch the figure to
  /// a PNG. The job judges its own staged render and installs it by rename; a thread here plays the
  /// sibling, truncating, rewriting and removing the destination throughout.
  #[test]
  fn a_sibling_clobbering_the_destination_never_switches_to_png() {
    use std::sync::atomic::{AtomicBool, Ordering};
    if !["mutool", "pdftocairo"]
      .iter()
      .any(|tool| svg_tool_or_skip(tool, "a_sibling_clobbering_the_destination"))
    {
      return;
    }
    let tmp = TempDir::new("sibling_clobber");
    let dir = tmp.join("out");
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("fig.pdf");
    std::fs::copy(
      format!(
        "{}/tests/fixtures/two_page_sizes.pdf",
        env!("CARGO_MANIFEST_DIR")
      ),
      &src,
    )
    .unwrap();
    let shared = dir.join("fig.svg");
    let stop = AtomicBool::new(false);
    let mut renders: Vec<String> = Vec::new();
    std::thread::scope(|s| {
      s.spawn(|| {
        while !stop.load(Ordering::Relaxed) {
          let _ = std::fs::write(&shared, b"<svg xmlns=\"http://www.w3.org/2000/svg\"");
          let _ = std::fs::remove_file(&shared);
        }
      });
      for round in 0..20 {
        let xml = format!(
          r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><graphics graphic="fig.pdf" candidates="{}"/></document>"#,
          src.display()
        );
        let doc_opts = crate::document::PostDocumentOptions {
          destination: Some(dir.join("out.html").display().to_string()),
          source_directory: Some(dir.display().to_string()),
          ..Default::default()
        };
        let doc = PostDocument::new_from_string(&xml, doc_opts).expect("parse");
        let mut graphics =
          Graphics::new(None, true).with_cache_policy(crate::graphics_cache::CachePolicy::Bypass);
        let nodes = graphics.to_process(&doc);
        let out = graphics.process(doc, nodes).expect("graphics process")[0].to_xml_string();
        // A vector render, whatever its name: since issue 995 a destination holding other bytes
        // (the sibling's) is never written over, so the figure may be named `x1.svg` instead.
        let src = out
          .split(r#" imagesrc=""#)
          .nth(1)
          .and_then(|rest| rest.split('"').next())
          .unwrap_or_default()
          .to_string();
        if !src.ends_with(".svg") {
          stop.store(true, Ordering::Relaxed);
          panic!("round {round}: the figure left its vector render:\n{out}");
        }
        renders.push(src);
      }
      stop.store(true, Ordering::Relaxed);
    });
    let mut left: Vec<String> = std::fs::read_dir(&dir)
      .unwrap()
      .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
      // The cache file, `LaTeXML-oxide.cache`, closed with its document.
      .filter(|name| {
        name != "fig.pdf"
          && name != "fig.svg"
          && name != "LaTeXML-oxide.cache"
          && !renders.contains(name)
      })
      .collect();
    left.sort();
    assert!(
      left.is_empty(),
      "no PNG and no staged file is left: {left:?}"
    );
  }

  /// `\includegraphics[page=2]` of a vector PDF renders page 2 (100×300 bp; page 1 is 300×100) and leaves
  /// no temp file: mutool's `%d` counts OUTPUT pages from 1, so a temp named for the source page was
  /// never found — pdftocairo drew the image and mutool's SVG stayed in the destination (witnesses
  /// 2305.12780, 1906.10268, 2406.07459, 2406.14311, 1709.02311). Each converter, then the pipeline.
  /// Fixture: `tests/fixtures/two_page_sizes.tex`.
  #[test]
  fn vector_svg_of_page_two_is_page_two() {
    use latexml_core::util::image::{svg_attr_value, svg_root_tag};
    let fixture = format!(
      "{}/tests/fixtures/two_page_sizes.pdf",
      env!("CARGO_MANIFEST_DIR")
    );
    let view_box = |path: &Path| {
      let text = std::fs::read_to_string(path).unwrap();
      svg_root_tag(&text)
        .and_then(|tag| svg_attr_value(tag, "viewBox"))
        .map(|v| v.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let listing = |dir: &Path| {
      let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
      names.sort();
      names
    };
    let tmp = TempDir::new("svg_page_two");
    type Converter = fn(&str, &str, Option<u32>) -> bool;
    let converters: [(&str, Converter); 2] = [
      ("mutool", Graphics::convert_image_svg_mutool),
      ("pdftocairo", Graphics::convert_image_svg_pdftocairo),
    ];
    let mut mutool = false;
    for (tool, convert) in converters {
      if !svg_tool_or_skip(tool, "svg_page_two") {
        continue;
      }
      mutool |= tool == "mutool";
      let dir = tmp.join(tool);
      std::fs::create_dir_all(&dir).unwrap();
      for (page, expected) in [(2, "0 0 100 300"), (1, "0 0 300 100")] {
        let dest = dir.join(format!("p{page}.svg"));
        assert!(
          convert(&fixture, dest.to_str().unwrap(), Some(page)),
          "{tool} converts page {page}"
        );
        assert_eq!(
          view_box(&dest).as_deref(),
          Some(expected),
          "{tool} page {page}"
        );
      }
      assert_eq!(listing(&dir), ["p1.svg", "p2.svg"], "{tool}");
    }
    // The pipeline: page=1 and page=2 of one source, each its own page's SVG, and nothing else.
    if !mutool {
      return;
    }
    let src = tmp.join("two_page_sizes.pdf");
    std::fs::copy(&fixture, &src).unwrap();
    let dest = tmp.join("out").join("out.html");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let xml = format!(
      r#"<document xmlns="http://dlmf.nist.gov/LaTeXML">
  <graphics graphic="two_page_sizes.pdf" candidates="{0}" options="page=1" xml:id="g1"/>
  <graphics graphic="two_page_sizes.pdf" candidates="{0}" options="page=2" xml:id="g2"/>
</document>"#,
      src.display()
    );
    let doc_opts = crate::document::PostDocumentOptions {
      destination: Some(dest.display().to_string()),
      source_directory: Some(tmp.path().display().to_string()),
      ..Default::default()
    };
    let doc = PostDocument::new_from_string(&xml, doc_opts).expect("parse");
    let mut graphics =
      Graphics::new(None, true).with_cache_policy(crate::graphics_cache::CachePolicy::Bypass);
    let nodes = graphics.to_process(&doc);
    assert_eq!(nodes.len(), 2);
    // The page is dropped here, and with it its cache, `LaTeXML-oxide.cache`, closed: no side file is left.
    let out = graphics.process(doc, nodes).expect("graphics process")[0].to_xml_string();
    let element = |id: &str| {
      let at = out.find(&format!(r#"xml:id="{id}""#)).unwrap();
      let tag = &out[out[..at].rfind('<').unwrap()..at + out[at..].find('>').unwrap()];
      let attr = |name: &str| {
        let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(tag[at..at + tag[at..].find('"')?].to_string())
      };
      [attr("imagesrc"), attr("imagewidth"), attr("imageheight")]
    };
    let some = |v: [&str; 3]| v.map(|s| Some(s.to_string()));
    assert_eq!(element("g1"), some(["x1.svg", "400", "133"]), "{out}");
    assert_eq!(element("g2"), some(["x2.svg", "133", "400"]), "{out}");
    let out_dir = dest.parent().unwrap();
    assert_eq!(
      listing(out_dir),
      ["LaTeXML-oxide.cache", "x1.svg", "x2.svg"],
      "{out}"
    );
    assert_eq!(
      view_box(&out_dir.join("x2.svg")).as_deref(),
      Some("0 0 100 300")
    );
  }
}
