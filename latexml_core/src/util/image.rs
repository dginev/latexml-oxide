//! Image helpers — port of `LaTeXML::Util::Image`.
//!
//! Perl counterpart: `lib/LaTeXML/Util/Image.pm`.
//!
//! Provides filesystem search for image candidates, minimal header-based
//! image size detection (PNG / JPEG / EPS) and the graphicx `sizer` that
//! converts keyval option strings into box dimensions. The Rust port is
//! intentionally narrower than the Perl original — Image::Magick is not
//! used at all; LaTeXML::Post::Graphics carries out any heavy-duty image
//! operations in a post-processing pass.

use std::path::{Path, PathBuf};

use crate::{
  BoxOps,
  common::{dimension::Dimension, numeric_ops::NumericOps, store::Stored},
  definition::{Definition, ExpansionBody},
  state,
  util::pdf_page::{PageBox, page_box},
  whatsit::Whatsit,
};

mod svg;
mod window;
pub use svg::{
  read_svg_root_tag, svg_attr_value, svg_implied_view_box, svg_number, svg_root_tag,
  with_svg_root_attrs, xml_start_tag,
};
pub use window::{crop_window, graphicx_ops_for, graphicx_ops_of_candidates, is_crop};

/// Perl: `image_candidates($path)` (Util::Image L43-57).
///
/// Returns comma-separated list of candidate paths for `path`, searching
/// GRAPHICSPATHS + SEARCHPATHS + SOURCEDIRECTORY. Paths are returned
/// relative to SOURCEDIRECTORY when possible, matching the Perl
/// `pathname_relative($_, $base)` post-filter.
pub fn image_candidates(path: &str) -> String { image_candidates_with(path, true) }

/// [`image_candidates`]; `fallbacks` says whether a name the search directories do not hold is asked of kpsewhich and,
/// with a graphics extension, retried under its base name (off for that retry itself).
fn image_candidates_with(path: &str, fallbacks: bool) -> String {
  // `\IfFileExists` looks a name up unquoted: `\set@curr@file`'s `\unquote@name` drops every `"` (latex.ltx:9654-9666),
  // so graphics.sty's `\Gin@getbase` finds `{"Figure_1".jpg}` as `Figure_1.jpg` (1907.03916, 2005.11727), as it finds a
  // name quoted whole.
  let unquoted = path.replace('"', "");
  // `.//x` is TeX's `./x` (`\includegraphics{\wdir/x.pdf}` with `\wdir` = `./`, 2605.12577; KNOWN_PERL_ERRORS #1343).
  let path = crate::util::pathname::dot_relative(unquoted.trim());
  if path.is_empty() {
    return String::new();
  }
  let mut search_dirs: Vec<String> = state::get_graphics_paths();
  search_dirs.extend(state::get_search_paths());
  let source_dir = state::lookup_string("SOURCEDIRECTORY");
  if !source_dir.is_empty() {
    search_dirs.push(source_dir.clone());
  }
  // Then each `\input@path` entry (a directory relative to the source): graphics.sty's `\Gin@getbase` tests every
  // name with `\IfFileExists` (graphics.sty:211-231), whose `\@iffileonpath` looks it up under each `\input@path`
  // entry (latex.ltx:9698), so pdflatex finds a `\includegraphics{502f01a.eps}` in `graphics/` under
  // `\def\input@path{{style/}{graphics/}{}}` (1112.0840's `arxiv-general.cfg`, 8 figures). After the directories above,
  // so a name they hold keeps its first candidate.
  for entry in crate::binding::content::input_path_entries() {
    let entry = entry.trim().trim_matches('"');
    if entry.is_empty() {
      continue;
    }
    let written = entry;
    let dir = if Path::new(entry).is_absolute() || source_dir.is_empty() {
      entry.to_string()
    } else {
      PathBuf::from(&source_dir)
        .join(entry)
        .to_string_lossy()
        .to_string()
    };
    if !search_dirs.contains(&dir) && crate::util::pathname::search_dir_allowed(written, &dir) {
      search_dirs.push(dir);
    }
  }
  let confined = crate::util::pathname::is_confined();
  if search_dirs.is_empty() && !confined {
    search_dirs.push(".".to_string());
  }

  // Perl `pathname_findall($path, types => ['*'], paths => …)` (Pathname.pm:325-371): in each search directory, the
  // files named as the image (its whole name, a dotted `b.v0.5_x` too) or that name with one more extension
  // (`^name\.\w+$`), case-insensitive matches only when no exact one exists. Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES
  // #477), as pdflatex takes them: a name whose extension has a graphics rule (`has_graphics_rule`) that names a file in
  // some directory is that file alone (`\Gin@getbase` tries the name over every `\input@path` entry before appending
  // any extension, graphics.sty:211-231 — Perl lists a `c.eps.png` beside `c.eps` too, and post would render it), or
  // failing that the file of that name in another case (kpathsea's `fig.pdf` for `fig.PDF`); any other name —
  // extensionless, or with an extension no rule reads, `b.v0.5_x`, `c.EPS` — lists its `name.ext` files before a bare
  // file of that name, which pdflatex takes only when no extended one exists (graphics.sty:205-231); only files are
  // candidates (Perl's list defers `-f`, Pathname.pm:391, and names a directory too).
  let has_extension = Path::new(path).extension().is_some();
  let source_path = if source_dir.is_empty() {
    None
  } else {
    Some(PathBuf::from(&source_dir))
  };
  // (a path naming no file, `..` or `/`, matches nothing here and goes on to kpsewhich below)
  let name = Path::new(path)
    .file_name()
    .map(|s| s.to_string_lossy().to_string())
    .unwrap_or_default();
  let name_lower = name.to_lowercase();
  // TeX tries each `\input@path` entry glued to the name as written (latex.ltx `\InputIfFileExists` over
  // `\input@path`), so `plots/` and `/example_1/a.pdf` are `plots//example_1/a.pdf`; a leading `/` that names no
  // file is read under each directory as TeX reads it (2409.13454's `\folder` = `/example_1/`), where joining an
  // absolute path would drop the directory (Perl searches only the name's own directory, Pathname.pm:328-329; #477).
  // The source directory and `SEARCHPATHS` count as such directories too, beyond pdflatex (which fails on the name
  // without a `\graphicspath`), as post's own fallback already glued it (latexml_post graphics.rs).
  // Confined, an absolute name outside the roots is never opened: it is only read under each directory, and refused
  // below when that finds nothing and it names a file (`\figpath/x.pdf` with an empty `\figpath`, 2605.05563,
  // 2605.19326, 2605.23388, 2605.30797).
  let outside_absolute = confined
    && crate::util::pathname::is_absolute(path)
    && !crate::util::pathname::read_allowed(path);
  let relative_name = if crate::util::pathname::read_allowed(path) && Path::new(path).exists() {
    path
  } else {
    path.trim_start_matches('/')
  };

  // Confined, a directory outside the roots is never listed; a name all of whose directories are is refused when it
  // names a file there, as is one whose only match is a link leading out of its folder.
  let mut listed_any = false;
  let mut unlisted: Vec<PathBuf> = Vec::new();
  let link_refused = std::cell::Cell::new(false);
  let found = search_dirs
    .iter()
    .filter(|_| !name.is_empty())
    .flat_map(|dir| {
      // Strip surrounding double-quotes from the search directory, symmetric to
      // the `path.trim_matches('"')` above. A quoted `\graphicspath{{"./dir"}}`
      // (or `\svgpath` / `--graphicspaths`) otherwise joins to a `"…"` path that
      // never resolves. See OXIDIZED_DESIGN #55.
      let dir = dir.trim().trim_matches('"');
      let base = PathBuf::from(dir).join(relative_name);
      let parent = base
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
      let allowed = !confined || crate::util::pathname::read_allowed(&parent.to_string_lossy());
      listed_any |= allowed;
      if !allowed {
        unlisted.push(base.clone());
      }
      allowed
        .then(|| std::fs::read_dir(parent).into_iter().flatten().flatten())
        .into_iter()
        .flatten()
    })
    .filter_map(|entry| {
      // the name first, so that only an entry named as the image costs a `stat`
      let fname = entry.file_name().to_string_lossy().to_string();
      image_file_name_match(&fname, &name, &name_lower)?;
      let full = entry.path();
      // Confined, judged before any test: a refused entry is tested only for whether it names a file (a link out to
      // one is refused, a dangling one is missing, as `refused_exists` decides).
      if confined && !crate::util::pathname::read_allowed(&full.to_string_lossy()) {
        link_refused.set(link_refused.get() || full.is_file());
        return None;
      }
      if !full.is_file() {
        return None;
      }
      // Perl relativizes every hit to SOURCEDIRECTORY via pathname_relative
      // (→ File::Spec->abs2rel), which emits a `../…` path for a graphic in a
      // SIBLING directory (issue #698: `\subimport*{../gfx_asset/}` reaching a
      // sideways tree). See `pathname::relative`, which now matches Perl (it
      // used to leak the absolute path on a non-descendant hit).
      let rel = match &source_path {
        Some(sp) => crate::util::pathname::relative(&full.to_string_lossy(), &sp.to_string_lossy()),
        None => full.to_string_lossy().to_string(),
      };
      Some((fname, rel))
    });
  let ImageCandidateLists {
    exact_names,
    extended_names,
    mut nocase_exact_names,
    nocase_candidates,
  } = image_candidate_lists(found, &name);
  // (an extensionless name is the file a search would take with a graphics extension)
  let names_a_file = |base: &Path| {
    crate::util::pathname::refused_exists(&base.to_string_lossy())
      || !has_extension
        && GRAPHICS_EXTENSIONS.iter().any(|ext| {
          crate::util::pathname::refused_exists(&format!("{}.{ext}", base.to_string_lossy()))
        })
  };
  let graphics_name = has_graphics_rule(&name);
  let mut candidates: Vec<String> = if graphics_name && !exact_names.is_empty() {
    exact_names
  } else if graphics_name && !nocase_exact_names.is_empty() {
    std::mem::take(&mut nocase_exact_names)
  } else {
    extended_names.into_iter().chain(exact_names).collect()
  };
  if candidates.is_empty() {
    candidates = if graphics_name {
      nocase_exact_names
        .into_iter()
        .chain(nocase_candidates)
        .collect()
    } else {
      nocase_candidates
        .into_iter()
        .chain(nocase_exact_names)
        .collect()
    };
  }
  // (an unlisted directory's file is refused when the listed ones find nothing, as `pathname::find` refuses an outside
  // candidate: `src/d -> ../far/deep` beside a real `--path` `opt/d` for `d/../img.png`)
  let unlisted_out = confined
    && candidates.is_empty()
    && !name.is_empty()
    && unlisted.iter().any(|base| names_a_file(base));
  let link_out = link_refused.get() && candidates.is_empty();
  let absolute_out = outside_absolute && candidates.is_empty() && names_a_file(Path::new(path));
  if unlisted_out || link_out || (absolute_out && fallbacks) {
    crate::util::pathname::refuse(path);
  }
  let refused = unlisted_out || link_out || absolute_out;

  // Perl image_candidates (Util/Image.pm L49-53): when the search directories hold nothing, kpsewhich finds the
  // TeX tree's file (mwe's `example-image-a`; only files that exist, so a missing image has no candidate), Perl
  // asking for `.png` then `.pdf`. Beyond Perl, the extensions are tried in `\Gin@extensions` order and the first
  // found wins (graphics.sty:206-209 `\@for\Gin@temp:=\Gin@extensions` over `\Gin@getbase`'s `\IfFileExists`, whose
  // `\openin` searches TeX's input path), so `example-image` is its `.pdf` (321.2pt, as pdflatex sets it), not the
  // `.png` beside it (401.5pt). A name with a graphics extension is asked as-is below (#230).
  if fallbacks && candidates.is_empty() && !has_graphics_extension(&name) {
    let mut extensions = graphics_extensions_in_order();
    if extensions.is_empty() {
      extensions = PDFTEX_GIN_EXTENSIONS.map(str::to_string).to_vec();
    }
    let names: Vec<String> = extensions
      .iter()
      .map(|ext| format!("{path}{ext}"))
      .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    if let Some(found) = crate::util::pathname::kpsewhich_tex_input(&names) {
      // Perl relativizes every candidate to SOURCEDIRECTORY (pathname_relative): a `../…` path for a hit in the
      // texmf tree, not an absolute machine path (issue #698).
      let rel = match &source_path {
        Some(sp) => crate::util::pathname::relative(&found, &sp.to_string_lossy()),
        None => found,
      };
      candidates.push(rel);
    }
  }

  // Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #230): a name WITH an extension
  // that the search paths do not hold is asked of kpsewhich as-is. Perl
  // consults kpsewhich only with `.png`/`.pdf` appended (Util/Image.pm:49-53;
  // the branch above, with `\Gin@extensions`), so a package-shipped asset
  // referenced by its full name — `\includegraphics[page=N]
  // {openmoji-color-all.pdf}` and the other icon galleries, 97.8 % of the
  // corpus's lost figures (~27,700) — never resolved although kpsewhich finds
  // it in the texmf tree. Guard: `cluster_package_guards::graphics_kpsewhich::
  // extensioned_texmf_graphic_is_a_candidate`.
  if fallbacks
    && candidates.is_empty()
    && has_extension
    && let Some(found) = crate::util::pathname::kpsewhich(&[path])
  {
    let rel = match &source_path {
      Some(sp) => crate::util::pathname::relative(&found, &sp.to_string_lossy()),
      None => found,
    };
    candidates.push(rel);
  }

  // Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #882): a name with a graphics extension that names no file anywhere
  // (`\includegraphics{recomb.eps}` where the author ran epstopdf and shipped only `recomb.pdf`) is retried under its
  // base name, its files of a graphics type the candidates, as post's `search_graphic_file` (latexml_post graphics.rs)
  // already finds the image: so the digestion-time sizer reads the real file and a sub-figure panel has its width
  // (1408.2843 Fig 1-2, 1503.04804 Fig 3; KNOWN_PERL_ERRORS #1137, where Perl's Image.pm:43-56 and post both lose it). A
  // requested file that exists, on the search paths or in the texmf tree, is found above and stays the only one, unless
  // no reader knows it (`x.tikz` without tikzscale): then the files of its base name may stand in for it.
  let unknown = has_extension
    && !candidates.is_empty()
    && !(candidates.iter()).any(|found| is_graphic(&resolve_candidate(found, &source_dir)));
  if fallbacks
    && !refused
    && (unknown || candidates.is_empty() && has_graphics_extension(&name))
    && path.ends_with(&name)
    && let Some(stem) = Path::new(&name)
      .file_stem()
      .map(|s| s.to_string_lossy().to_string())
    && !stem.is_empty()
  {
    let base = format!("{}{stem}", &path[..path.len() - name.len()]);
    let mut twins: Vec<String> = image_candidates_with(&base, false)
      .split(',')
      .filter(|found| {
        let found_name = found.rsplit('/').next().unwrap_or(found);
        has_graphics_extension(found_name)
          && Path::new(found_name)
            .file_stem()
            .is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(&stem))
      })
      .map(str::to_string)
      .collect();
    in_graphics_type_order(&mut twins);
    candidates.extend(twins);
  }

  // What an earlier run wrote into its destination is no file of the author's (converting in place).
  if candidates.len() > 1 {
    let author: Vec<String> = candidates
      .iter()
      .filter(|c| !is_own_output(&resolve_candidate(c, &source_dir)))
      .cloned()
      .collect();
    if !author.is_empty() {
      candidates = author;
    }
  }

  // Deduplicate while preserving order
  let mut seen = rustc_hash::FxHashSet::default();
  candidates.retain(|c| seen.insert(c.clone()));

  // Perl image_candidates (Util/Image.pm) returns ($path, @candidates) where
  // @candidates holds only files actually found (pathname_findall + kpsewhich);
  // graphicx.sty sets `candidates => join(',', @candidates)`, so a missing file
  // yields an EMPTY candidates string (the attribute is then omitted) while the
  // `graphic` attribute still carries the raw path. The earlier Rust port fell
  // back to the raw path here, emitting `candidates="missing.png"` where Perl
  // emits no candidates at all. Return empty to match.
  candidates.join(",")
}

/// State key: the files that an earlier run wrote into the destination directory, as the system names them. The front
/// end that knows the destination fills it.
const OWN_OUTPUTS: &str = "OWN_OUTPUTS";

/// Tell the image search which files an earlier run wrote ([`image_candidates`] leaves them out).
pub fn set_own_outputs(files: impl IntoIterator<Item = PathBuf>) {
  state::remove_value(OWN_OUTPUTS);
  for file in files {
    if let Ok(file) = file.canonicalize() {
      let _ = state::push_value(OWN_OUTPUTS, stored_path(&file));
    }
  }
}

fn stored_path(path: &Path) -> Stored { Stored::from(path.to_string_lossy().into_owned()) }

fn is_own_output(path: &Path) -> bool {
  state::with_vecdeque(OWN_OUTPUTS, |own| {
    own.is_some_and(|own| {
      path
        .canonicalize()
        .is_ok_and(|path| own.contains(&stored_path(&path)))
    })
  })
}

/// The files one image search found, by how each matches the image's name ([`image_candidate_lists`]).
#[derive(Debug, Default, PartialEq)]
struct ImageCandidateLists {
  /// The name itself.
  exact_names:        Vec<String>,
  /// The name and one more extension (`fig` → `fig.pdf`).
  extended_names:     Vec<String>,
  /// The name itself in another case.
  nocase_exact_names: Vec<String>,
  /// The name and one more extension, in another case.
  nocase_candidates:  Vec<String>,
}

/// The image `name`'s candidates among `found`: each a directory entry's file name and the path to list it under,
/// the search directories in their search order, each directory's entries in whatever order it lists them. Each
/// list comes out in TeX's order ([`in_graphics_type_order`]: by type, then search directory, then name), not the
/// directory's. Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #883): Perl's `pathname_findall` returns `readdir`'s order
/// within a directory (Pathname.pm:350-371), which the filesystem decides, and the leading directory's hits first
/// (Pathname.pm:375); an extensionless `\includegraphics{fig}` beside `fig.png` and `fig.pdf` listed them in an order
/// that differed from one host to the next, and the first readable one is the one the digestion-time sizer reads
/// (det354 4b; witness 2011.14197, whose `fig3..6.eps,.pdf` are now `.pdf,.eps`). Type before directory is TeX's
/// order: graphics.sty:206-224 runs `\@for\Gin@temp:=\Gin@extensions` outermost, the path search inside
/// `\IfFileExists`.
fn image_candidate_lists(
  found: impl IntoIterator<Item = (String, String)>,
  name: &str,
) -> ImageCandidateLists {
  let name_lower = name.to_lowercase();
  let mut lists = ImageCandidateLists::default();
  for (fname, rel) in found {
    let Some(exact) = image_file_name_match(&fname, name, &name_lower) else {
      continue;
    };
    if !exact && fname.to_lowercase() == name_lower {
      lists.nocase_exact_names.push(rel);
    } else if !exact {
      lists.nocase_candidates.push(rel);
    } else if fname == name {
      lists.exact_names.push(rel);
    } else {
      lists.extended_names.push(rel);
    }
  }
  for list in [
    &mut lists.exact_names,
    &mut lists.extended_names,
    &mut lists.nocase_exact_names,
    &mut lists.nocase_candidates,
  ] {
    in_graphics_type_order(list);
  }
  lists
}

/// Whether `name` ends in an extension pdftex.def has a graphics rule for (`\Gin@rule@.<ext>`, pdftex.def:601-612,
/// case as written): graphics.sty:211-231 then takes the name as given before appending any extension, so
/// `\includegraphics{c.eps}` names that file and not a `c.eps.png` beside it, while `c.EPS` (no rule) tries the
/// appended extensions first.
fn has_graphics_rule(name: &str) -> bool {
  const RULED_EXTENSIONS: [&str; 12] = [
    "jpg", "jpeg", "JPG", "JPEG", "jb2", "jbig2", "png", "PNG", "mps", "pdf", "PDF", "eps",
  ];
  Path::new(name)
    .extension()
    .is_some_and(|ext| RULED_EXTENSIONS.iter().any(|r| ext == *r))
}

/// The extensions a graphics driver reads, in the order a name without one tries them: pdftex.def's `\Gin@extensions`
/// (`.pdf,.png,.jpg,.mps,.jpeg,.jbig2,.jb2`, then their uppercase `.PDF,…,.JB2`, pdftex.def:597-600), then `.eps`
/// (epstopdf-base.sty:498-505 appends it), dvips.def's `.ps` and the formats post converts. Written lowercase, the first
/// [`GIN_EXTENSIONS`] pdftex.def's; [`graphics_type_rank`] places the other-case variants.
const GRAPHICS_EXTENSIONS: [&str; 14] = [
  "pdf", "png", "jpg", "mps", "jpeg", "jbig2", "jb2", "eps", "ps", "svg", "gif", "tif", "tiff",
  "bmp",
];

/// How many of [`GRAPHICS_EXTENSIONS`] are pdftex.def's lowercase `\Gin@extensions` (pdftex.def:597-598).
const GIN_EXTENSIONS: usize = 7;

/// Whether `name` ends in an extension a graphics driver reads ([`GRAPHICS_EXTENSIONS`]), case aside — the names
/// kpsewhich is not asked for with an extension appended.
fn has_graphics_extension(name: &str) -> bool {
  graphics_type_rank(name) < 4 * GRAPHICS_EXTENSIONS.len()
}

/// `candidates` in TeX's order, not the directory's: by type ([`graphics_extensions_in_order`], then
/// [`graphics_type_rank`]: pdftex.def's `\Gin@extensions` order, pdftex.def:597-600), then by search directory (each
/// type is looked for along the `\graphicspath`/`\input@path` entries in turn, latex.ltx:9698 `\@iffileonpath`, so
/// `\graphicspath{{new/}{figs/}}` takes `new/plot.pdf` before `figs/plot.pdf`; the directories in the order the search
/// listed their hits), then by name within one directory. One difference stays: LaTeX's `\IfFileExists` tries the bare
/// name in the working directory first (latex.ltx:1095-1102), where `search_dirs` lists the source directory last
/// (review rev78v3 finding 2; a SYNC row). The base-name retry's hits were listed as `read_dir` gave them, so 0907.3747
/// had `nuebar.pdf,nuebar.ps` beside `nuebar_limit.ps,nuebar_limit.pdf`, and the sizer reads the first readable one
/// (review rev78v finding 3; rev78v2 finding 2, where a tie-break by full path put `figs/` first).
fn in_graphics_type_order(candidates: &mut [String]) {
  let declared = graphics_extensions_in_order();
  let directory = |found: &str| {
    found
      .rsplit_once('/')
      .map_or("", |(dir, _)| dir)
      .to_string()
  };
  let mut directories: Vec<String> = Vec::new();
  for found in candidates.iter() {
    let dir = directory(found);
    if !directories.contains(&dir) {
      directories.push(dir);
    }
  }
  candidates.sort_by_cached_key(|found| {
    let found_name = found.rsplit('/').next().unwrap_or(found);
    let dir = directory(found);
    (
      declared_rank(found_name, &declared),
      graphics_type_rank(found_name),
      directories.iter().position(|d| *d == dir),
      found_name.to_string(),
    )
  });
}

/// The extensions a name without one is tried with, in order, each as written with its dot (`.eps`): the live
/// `\Gin@extensions` (graphics.sty:206-209), which graphics_sty.rs seeds as pdftex.def:597-600 and epstopdf-base's
/// `.eps` set it ([`GRAPHICS_EXTENSIONS`]' order), as the document declared them (graphics.sty:116-117
/// `\DeclareGraphicsExtensions`) or edited them (grfext's `\AppendGraphicsExtensions`, `\PrependGraphicsExtensions`,
/// `\RemoveGraphicsExtensions`). One order for the search directories' candidates ([`in_graphics_type_order`]) and
/// the TeX tree's (kpsewhich); empty without the graphics binding, where the driver's order stands
/// ([`graphics_type_rank`], [`PDFTEX_GIN_EXTENSIONS`]).
fn graphics_extensions_in_order() -> Vec<String> {
  let Some(Stored::Expandable(defn)) = state::lookup_meaning(&crate::T_CS!("\\Gin@extensions"))
  else {
    return Vec::new();
  };
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return Vec::new();
  };
  body
    .to_string()
    .split(',')
    .map(|ext| ext.trim().to_string())
    .filter(|ext| ext.starts_with('.') && ext.len() > 1)
    .collect()
}

/// pdftex.def's `\Gin@extensions` (pdftex.def:597-600), the list graphics_sty.rs seeds.
const PDFTEX_GIN_EXTENSIONS: [&str; 13] = [
  ".pdf", ".png", ".jpg", ".mps", ".jpeg", ".jbig2", ".jb2", ".PDF", ".PNG", ".JPG", ".JPEG",
  ".JBIG2", ".JB2",
];

/// The place of `name`'s extension among the `declared` ones ([`graphics_extensions_in_order`]), its case aside: TeX
/// tries a name without an extension with each of `\Gin@extensions` in turn (graphics.sty:206-224), so after
/// `\DeclareGraphicsExtensions{.pdf,.eps,.png}` a `fig` beside `fig.png` and `fig.eps` is `fig.eps` (2107.02597's
/// gnuplot figures); and kpathsea finds each name as written, then in another case (TL's `texmf_casefold_search=1`),
/// so a `.png` entry finds `nsfnet.PNG` before the `.eps` the driver appends at `\begin{document}` (1608.05172, whose
/// pdflatex log reads `<./img/nsfnet.PNG>` beside `img/nsfnet.eps`; review rev79a2 finding 2): the place, then
/// `false` for the entry's own case before `true` for another. An extension it does not declare comes after them
/// (TeX does not try it). All equal when nothing was declared.
fn declared_rank(name: &str, declared: &[String]) -> (usize, bool) {
  declared
    .iter()
    .enumerate()
    .find_map(|(place, ext)| {
      let start = name
        .len()
        .checked_sub(ext.len())
        .filter(|start| *start > 0)?;
      let tail = name.get(start..)?;
      tail
        .eq_ignore_ascii_case(ext)
        .then(|| (place, tail != ext.as_str()))
    })
    .unwrap_or((declared.len(), false))
}

/// The place of `name`'s extension in the order pdftex tries them: pdftex.def's `\Gin@extensions` lowercase, then in
/// another case (`.PDF`, as it lists `.PDF,.PNG,…` after them, pdftex.def:597-600), then the rest of
/// [`GRAPHICS_EXTENSIONS`] (`.eps` first, which epstopdf-base appends) lowercase, then in another case; past all four
/// for any other extension.
fn graphics_type_rank(name: &str) -> usize {
  let n = GRAPHICS_EXTENSIONS.len();
  let Some(ext) = Path::new(name).extension().map(|e| e.to_string_lossy()) else {
    return 4 * n;
  };
  let Some(index) = GRAPHICS_EXTENSIONS
    .iter()
    .position(|g| ext.eq_ignore_ascii_case(g))
  else {
    return 4 * n;
  };
  let other_case = GRAPHICS_EXTENSIONS[index] != ext;
  match (index < GIN_EXTENSIONS, other_case) {
    (true, false) => index,
    (true, true) => n + index,
    (false, false) => 2 * n + index,
    (false, true) => 3 * n + index,
  }
}

/// Whether the directory entry `entry` is the image `name`: the name itself or the name and one extension of word
/// characters (`fig` → `fig.pdf`, not `fig.old.pdf`; `b.v0.5_x` → `b.v0.5_x.pdf`), as Perl's `candidate_pathnames`
/// matches with types `['*']` (Pathname.pm:350-371): `Some(true)` exactly, `Some(false)` only ignoring case
/// (`name_lower` the name lowercased).
fn image_file_name_match(entry: &str, name: &str, name_lower: &str) -> Option<bool> {
  let matches = |entry: &str, name: &str| {
    entry == name
      || entry
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|ext| !ext.is_empty() && ext.chars().all(|c| c.is_alphanumeric() || c == '_'))
  };
  if matches(entry, name) {
    Some(true)
  } else if matches(&entry.to_lowercase(), name_lower) {
    Some(false)
  } else {
    None
  }
}

/// One graphicx transformation, as compiled from the option string.
///
/// Port of the `@transform` list Perl `image_graphicx_parse` builds
/// (`Util/Image.pm` L142-196). Lengths are in **bp**, the unit `to_bp` yields,
/// and angles in degrees counter-clockwise, as graphicx states them.
#[derive(Debug, Clone, PartialEq)]
pub enum GraphicxOp {
  /// `page=N` — which page of a multi-page source to take.
  Page(u32),
  /// `trim=l b r t` — amounts to remove from each edge.
  Trim {
    l: f64,
    b: f64,
    r: f64,
    t: f64,
  },
  /// `viewport=llx lly urx ury` — an absolute box (Perl's `clip` op).
  Clip {
    l: f64,
    b: f64,
    r: f64,
    t: f64,
  },
  /// `angle=N`, counter-clockwise.
  Rotate(f64),
  Reflect,
  /// `scale=`/`xscale=`/`yscale=`.
  Scale {
    x: f64,
    y: f64,
  },
  /// `width=`/`height=`/`totalheight=`. A dimension left `None` is derived
  /// from the other through the aspect ratio; Perl spells that as a 999999
  /// sentinel with `keep_aspect` forced on (L188-189).
  ScaleTo {
    w:           Option<f64>,
    h:           Option<f64>,
    keep_aspect: bool,
  },
}

/// A TeX/graphicx length in **bp**. Port of Perl `to_bp` + `%BP_conversions`
/// (`Util/Image.pm` L198-210), including its `true`-prefix strip (`truept`) and
/// its "unknown unit counts as bp" fallback. A value that is not a length at
/// all yields 1, exactly as Perl's `else { return 1 }` does.
pub fn to_bp(x: &str) -> f64 {
  let x = x.trim();
  let split = x
    .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '+' && c != '-')
    .unwrap_or(x.len());
  let (num, unit) = x.split_at(split);
  let Ok(v) = num.parse::<f64>() else {
    return 1.0;
  };
  let unit = unit.trim().strip_prefix("true").unwrap_or(unit.trim());
  let factor = match unit {
    "" | "bp" => 1.0,
    "pt" => 72.0 / 72.27,
    "pc" => 12.0 * 72.0 / 72.27,
    "in" => 72.0,
    "cm" => 72.0 / 2.54,
    "mm" => 72.0 / 25.4,
    "dd" => (72.0 / 72.27) * (1238.0 / 1157.0),
    "cc" => 12.0 * (72.0 / 72.27) * (1238.0 / 1157.0),
    "sp" => 72.0 / 72.27 / 65536.0,
    // Perl: `($u && $BP_conversions{$u}) || 1` — an unrecognised unit falls
    // back to a factor of 1, i.e. the number is taken as bp.
    _ => 1.0,
  };
  v * factor
}

/// Does every key of a graphic's `options` size the image as pdfTeX would (`IMAGE_SIZED`): a key
/// [`parse_graphicx_options`] applies, one graphicx leaves its size to (`clip`, `draft`, …), or one of adjustbox's `export`
/// that only places it? A key it does not apply (`max width=5cm`), or only for some files (`bb`, `natwidth`:
/// [`graphicx_ops_for`]), leaves the image unmeasured.
pub fn graphicx_options_sized(options: &str) -> bool {
  // Each key of adjustbox wraps the image as sized so far (adjustbox.sty:481-489, :719-751, :950-984; graphbox has none of
  // these names), and a size key after it scales the wrapping box (`\Gin@esetsize`): the image's own size only for a
  // `width` or `scale` after a shift (`valign`, `raise`) of an image not sized before.
  let (mut sized, mut shifted, mut shifted_sized, mut spread) = (false, false, false, false);
  options.split(',').all(|option| {
    match option.split_once('=').map_or(option, |(key, _)| key).trim() {
      "width" | "scale" => {
        sized = true;
        !spread && !shifted_sized
      },
      "height" | "totalheight" | "xscale" | "yscale" => {
        sized = true;
        !spread && !shifted
      },
      "valign" | "raise" => {
        shifted_sized |= sized;
        shifted = true;
        true
      },
      "left" | "right" | "center" | "inner" | "outer" => {
        spread = true;
        true
      },
      "" | "angle" | "keepaspectratio" | "page" | "viewport" | "trim" | "clip" | "draft"
      | "final" | "interpolate" | "decodearray" | "quiet" => true,
      _ => false,
    }
  })
}

/// Compile a graphicx option string into the transformation sequence.
///
/// Port of Perl `image_graphicx_parse` (`Util/Image.pm` L142-196). Key order
/// matters and is Perl's, in two ways:
///
/// * A rotation is applied **before** scaling when no sizing option preceded
///   the `angle` in the source string, and after it otherwise. Perl decides
///   this the instant it parses `angle` (`$rotfirst = !($width || $height ||
///   $xscale || $yscale)`, L168), from the keys seen *so far* — so
///   `angle=90,width=100pt` rotates then scales, while `width=100pt,angle=90`
///   scales then rotates. graphicx really behaves this way and pdflatex agrees:
///   the first is ~100x200, the second ~50x100 for a 200x100 source. We capture
///   `rot_first` at the same point, not from the final key set.
///
/// `pc` differs from Perl by design: Perl's table has `pc => 12/72.27`, which
/// is 12 *TeX pt* expressed in bp only if you also drop the pt→bp step — a pica
/// is 12 pt, so the factor is `12 * 72/72.27`. Perl's value makes a 1pc box
/// 0.166bp instead of 11.955bp. Ours is the correct one; no test in the corpus
/// exercised `pc`.
pub fn parse_graphicx_options(options: &str) -> Vec<GraphicxOp> {
  let (mut width, mut height) = (None, None);
  let (mut xscale, mut yscale) = (None, None);
  let (mut aspect, mut angle, mut page) = (false, 0.0f64, None);
  let (mut viewport, mut is_trim) = (None, false);
  // Set the instant `angle` is parsed, from the sizing keys seen so far — NOT
  // recomputed from the final key set. Perl `image_graphicx_parse` L168.
  let mut rot_first = false;
  for opt in options.split(',') {
    let opt = opt.trim();
    if opt.is_empty() {
      continue;
    }
    let (key, val) = match opt.split_once('=') {
      Some((k, v)) => (k.trim(), v.trim()),
      None => (opt, ""),
    };
    let box4 = |v: &str| {
      let n: Vec<f64> = v.split_whitespace().map(to_bp).collect();
      if n.len() == 4 {
        Some((n[0], n[1], n[2], n[3]))
      } else {
        None
      }
    };
    match key {
      "width" => width = Some(to_bp(val)),
      "height" | "totalheight" => height = Some(to_bp(val)),
      "scale" => {
        let s = val.parse::<f64>().ok();
        xscale = s;
        yscale = s;
      },
      "xscale" => xscale = val.parse::<f64>().ok(),
      "yscale" => yscale = val.parse::<f64>().ok(),
      "angle" => {
        angle = val.parse::<f64>().unwrap_or(0.0);
        rot_first = width.is_none() && height.is_none() && xscale.is_none() && yscale.is_none();
      },
      "keepaspectratio" => aspect = val != "false",
      "page" => page = val.parse::<u32>().ok(),
      "viewport" => {
        viewport = box4(val);
        is_trim = false;
      },
      "trim" => {
        viewport = box4(val);
        is_trim = true;
      },
      _ => {},
    }
  }

  let mut ops = Vec::new();
  if let Some(p) = page {
    ops.push(GraphicxOp::Page(p));
  }
  if let Some((a, b, c, d)) = viewport {
    ops.push(if is_trim {
      GraphicxOp::Trim { l: a, b, r: c, t: d }
    } else {
      GraphicxOp::Clip { l: a, b, r: c, t: d }
    });
  }
  if rot_first && angle != 0.0 {
    ops.push(GraphicxOp::Rotate(angle));
  }
  match (width, height, xscale, yscale) {
    // Perl L187-189: a single dimension forces aspect preservation, whatever
    // `keepaspectratio` said.
    (Some(w), Some(h), ..) => ops.push(GraphicxOp::ScaleTo {
      w:           Some(w),
      h:           Some(h),
      keep_aspect: aspect,
    }),
    (Some(w), None, ..) => ops.push(GraphicxOp::ScaleTo {
      w:           Some(w),
      h:           None,
      keep_aspect: true,
    }),
    (None, Some(h), ..) => ops.push(GraphicxOp::ScaleTo {
      w:           None,
      h:           Some(h),
      keep_aspect: true,
    }),
    (None, None, Some(x), Some(y)) => ops.push(GraphicxOp::Scale { x, y }),
    (None, None, Some(x), None) => ops.push(GraphicxOp::Scale { x, y: 1.0 }),
    (None, None, None, Some(y)) => ops.push(GraphicxOp::Scale { x: 1.0, y }),
    (None, None, None, None) => {},
  }
  if !rot_first && angle != 0.0 {
    ops.push(GraphicxOp::Rotate(angle));
  }
  ops
}

/// Apply a compiled transformation sequence to a natural size.
///
/// Port of Perl `image_graphicx_size` (`Util/Image.pm` L221-256), generalised
/// over the output unit so the engine and the post-processor share one algebra:
///
/// * `units_per_bp` scales a bp-valued option into the caller's unit —
///   `DPI/72.27` for device pixels (Perl's `$dppt`), `72.27/72` for TeX pt.
/// * `quantize` applies Perl's `ceil` at each sizing step. True in pixel space,
///   where a fractional device pixel is meaningless; false in pt space, where
///   rounding the box to 1/100 inch would be a needless loss of precision.
///
/// `Page` is a selector, not a geometric transform, so it is skipped here —
/// callers read it out separately.
pub fn apply_graphicx_ops(
  mut w: f64,
  mut h: f64,
  ops: &[GraphicxOp],
  units_per_bp: f64,
  quantize: bool,
) -> (f64, f64) {
  // (a hair over a whole pixel is that pixel, as in `graphicx_crop_rect`)
  let round = |v: f64| if quantize { (v - 1e-6).ceil() } else { v };
  for op in ops {
    match *op {
      GraphicxOp::Page(_) | GraphicxOp::Reflect => {},
      GraphicxOp::Scale { x, y } => {
        w = round(w * x);
        h = round(h * y);
      },
      GraphicxOp::ScaleTo { w: rw, h: rh, keep_aspect } => {
        let (tw, th) = (rw.map(|v| v * units_per_bp), rh.map(|v| v * units_per_bp));
        match (tw, th) {
          (Some(tw), Some(th)) if keep_aspect => {
            // Perl L234 `return unless $w && $h` — a degenerate natural size
            // carries no aspect ratio to preserve, and Perl abandons the whole
            // computation rather than guess. The sizer then reports 0.
            if w <= 0.0 || h <= 0.0 {
              return (0.0, 0.0);
            }
            // Perl L233-236: honour the less extreme request, so the result
            // fits inside the requested box.
            if tw / w < th / h {
              h = h * tw / w;
              w = tw;
            } else {
              w = w * th / h;
              h = th;
            }
            w = round(w);
            h = round(h);
          },
          (Some(tw), Some(th)) => {
            w = round(tw);
            h = round(th);
          },
          // A single dimension always preserves aspect (Perl compiles it as a
          // scale-to with a 999999 sentinel and `keep_aspect` forced on), so
          // the same degenerate-size bail applies.
          (Some(tw), None) => {
            if w <= 0.0 || h <= 0.0 {
              return (0.0, 0.0);
            }
            h = round(h * tw / w);
            w = round(tw);
          },
          (None, Some(th)) => {
            if w <= 0.0 || h <= 0.0 {
              return (0.0, 0.0);
            }
            w = round(w * th / h);
            h = round(th);
          },
          (None, None) => {},
        }
      },
      GraphicxOp::Rotate(deg) => {
        // Perl L239-242: `$rad = -$a1 * pi/180`, then the axis-aligned bounding
        // box of the rotated rectangle. Not quantized — Perl does not ceil here.
        let rad = -deg * std::f64::consts::PI / 180.0;
        let (s, c) = (rad.sin(), rad.cos());
        let (nw, nh) = ((w * c).abs() + (h * s).abs(), (w * s).abs() + (h * c).abs());
        w = nw;
        h = nh;
      },
      GraphicxOp::Trim { l, b, r, t } => {
        // Perl L248-250: shrink by the trimmed edges.
        w = round(w - (l + r) * units_per_bp);
        h = round(h - (t + b) * units_per_bp);
      },
      GraphicxOp::Clip { l, b, r, t } => {
        // Perl L252-253: the viewport box IS the new extent.
        w = round((r - l) * units_per_bp);
        h = round((t - b) * units_per_bp);
      },
    }
  }
  (w.max(0.0), h.max(0.0))
}

/// The pixel rectangle a `trim`/`viewport` op keeps of a `w`×`h` raster, as
/// `(x, y, width, height)` from its top-left corner; `None` when the box keeps
/// the whole image or no pixel of it. Port of Perl `image_graphicx_complex`'s
/// trim/clip arm (`Util/Image.pm` L400-418): TeX measures the box from the
/// lower-left corner and ImageMagick from the upper-left. `px_per_bp` is the
/// raster's own resolution over 72 (DIVERGENCES #337: Perl divides by 72.27 and
/// reads the resolution without its unit). A window past an edge of the image
/// keeps its size, as in TeX, so `x` and `y` may be negative (Perl cuts it to the
/// image); one with a side of over 4096 pixels, and of the image's, is cut.
pub fn graphicx_crop_rect(
  w: u32,
  h: u32,
  op: &GraphicxOp,
  px_per_bp: f64,
) -> Option<(i32, i32, u32, u32)> {
  const MAX_SIDE: f64 = 4096.0;
  let (wf, hf) = (w as f64, h as f64);
  // A length in pt reaches here as bp through 72/72.27, so a whole number of
  // pixels can land a hair off it (`100.375pt` is 100.00000000000001bp):
  // snap within a millionth before rounding, or the box gains a pixel row.
  let floor = |v: f64| (v + 1e-6).floor();
  let ceil = |v: f64| (v - 1e-6).ceil();
  let (x0, y0, ww, hh) = match *op {
    // Amounts to trim: left, bottom, right, top.
    GraphicxOp::Trim { l, b, r, t } => (
      floor(l * px_per_bp),
      floor(t * px_per_bp),
      ceil(wf - (l + r) * px_per_bp),
      ceil(hf - (t + b) * px_per_bp),
    ),
    // The box itself: lower-left and upper-right corners.
    GraphicxOp::Clip { l, b, r, t } => (
      floor(l * px_per_bp),
      floor(hf - t * px_per_bp),
      ceil((r - l) * px_per_bp),
      ceil((t - b) * px_per_bp),
    ),
    _ => return None,
  };
  let cut = ww > MAX_SIDE.max(wf) || hh > MAX_SIDE.max(hf);
  // The kept span of a side `size` long; a pixel past its edge is the rounding's.
  let span = |from: f64, length: f64, size: f64| {
    let (from, to) = (from, from + length);
    (
      if cut || from >= -1.0 {
        from.max(0.0)
      } else {
        from
      },
      if cut || to <= size + 1.0 {
        to.min(size)
      } else {
        to
      },
    )
  };
  let ((left, right), (top, bottom)) = (span(x0, ww, wf), span(y0, hh, hf));
  let whole = left == 0.0 && top == 0.0 && right == wf && bottom == hf;
  let empty = right - left < 1.0 || bottom - top < 1.0;
  let apart = left >= wf || top >= hf || right <= 0.0 || bottom <= 0.0;
  (!whole && !empty && !apart).then_some((
    left as i32,
    top as i32,
    (right - left) as u32,
    (bottom - top) as u32,
  ))
}

/// The resolution pdfTeX sizes a raster of `pixels` (width, height) at, in dots per inch, as `\pdfximage` does
/// (pdftex.web:34488-34515): its own, a PNG's `pHYs` chunk (unit 1 is per metre) rounded to whole dpi or a JPEG's
/// density from the segment right after SOI (`jpeg_resolution_dpi`) — pdflatex measures an 11811 px/m PNG at 300 dpi and
/// a 118 px/cm JPEG at 299 —, unless it states none, only an aspect ratio (unit 0), or one pdfTeX ignores
/// (`pdftex_raster_resolution`); else `\pdfimageresolution` ([`pdf_image_resolution`]), with pdfTeX's Warning, when
/// `warn`, if it ignores one the file states. Reads the head only: both come before the pixels.
pub fn raster_sizing_dpi(path: &str, pixels: (f64, f64), warn: bool) -> (f64, f64) {
  resolution_or_default(path, pdftex_raster_resolution(path, pixels), warn)
}

fn resolution_or_default(
  path: &str,
  stated: Result<(f64, f64), Option<&'static str>>,
  warn: bool,
) -> (f64, f64) {
  stated.unwrap_or_else(|ignored| {
    if let Some(why) = ignored.filter(|_| warn) {
      Warn!(
        "unexpected",
        "resolution",
        s!("{why} image resolution ignored in {path}")
      );
    }
    let res = pdf_image_resolution();
    (res, res)
  })
}

/// The resolution a graphic's raster is shown at, in the engine's box and in post: [`raster_sizing_dpi`], but one that
/// states less than 10 dpi on both axes is a slip and is ignored with pdfTeX's Warning (cond-mat/0201163's 201 px JPEGs
/// at 1 dpi, 19,296 px wide; DG 2026-12-11). 2409.11430's icon states 31x3 dpi and means it.
pub fn graphic_dpi(path: &str, pixels: (f64, f64), warn: bool) -> (f64, f64) {
  let stated = pdftex_raster_resolution(path, pixels).and_then(|(x, y)| {
    if x < 10.0 && y < 10.0 {
      Err(Some("implausibly small"))
    } else {
      Ok((x, y))
    }
  });
  resolution_or_default(path, stated, warn)
}

/// The resolution the raster at `path` states, if pdfTeX keeps it for its `(x, y)` pixels (pdftex.web:34488-34505, in
/// its order): above 65535 dpi on either axis it is "too large"; both axes 0 is no resolution (no warning); else one inch
/// (`one_inch` = 226 px, :15812) or more per stated dot on either axis, a zero axis among them, is "too small" — a
/// 300 px image stating 1 dpi would be 28800 px wide. `Err` carries the reason pdfTeX warns with, if any.
fn pdftex_raster_resolution(
  path: &str,
  (x, y): (f64, f64),
) -> Result<(f64, f64), Option<&'static str>> {
  let Some((xr, yr)) = stated_raster_resolution(path) else {
    return Err(None);
  };
  if xr > 65535.0 || yr > 65535.0 {
    Err(Some("too large"))
  } else if xr == 0.0 && yr == 0.0 {
    Err(None)
  } else if x / 226.0 >= xr || y / 226.0 >= yr {
    Err(Some("too small"))
  } else {
    Ok((xr, yr))
  }
}

/// `\pdfimageresolution` as pdftex.web:34511-34515 applies it to a raster stating no usable resolution: the register
/// clamped to 0..65535, and 72 dpi when that is 0 (`ext_xn_over_d(one_hundred_inch, x, 7200)`). In post, once the
/// engine's registers are gone, what [`set_image_resolution`] kept of it.
pub fn pdf_image_resolution() -> f64 {
  let res = match state::lookup_register_quiet("\\pdfimageresolution") {
    Some(crate::RegisterValue::Number(n)) => n.0.clamp(0, 65535) as f64,
    _ => state::lookup_float(IMAGE_RESOLUTION).map_or(72.0, |res| res.0),
  };
  if res > 0.0 { res } else { 72.0 }
}

const IMAGE_RESOLUTION: &str = "PDF_IMAGE_RESOLUTION";

/// Keep the document's [`pdf_image_resolution`] for post ([`crate::PostStateValues`]).
pub fn set_image_resolution(res: f64) {
  state::assign_value(
    IMAGE_RESOLUTION,
    crate::common::float::Float(res),
    Some(state::Scope::Global),
  );
}

/// What a graphic file holds, by its first bytes: drawn (PDF, PostScript), so a converter renders it at a density, or
/// a raster's pixels (PNG, JPEG, GIF, TIFF, BMP, WebP), which `-density` does not resample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicContent {
  Pdf,
  PostScript,
  Raster,
}

/// [`GraphicContent`] of the file at `path`, whatever its name (a PDF or EPS saved as `.pstex`, cond-mat0603250's
/// `loop.pstex`); `None` when the head is none of them (a compressed `.eps.gz` among them).
pub fn graphic_content(path: &Path) -> Option<GraphicContent> { content_of_head(&file_head(path)?) }

/// The first bytes of the file at `path`, enough for [`content_of_head`].
fn file_head(path: &Path) -> Option<Vec<u8>> {
  use std::io::Read;
  let mut head = vec![0u8; 12];
  let n = open_file_resilient(path)?.read(&mut head).ok()?;
  head.truncate(n);
  Some(head)
}

fn content_of_head(head: &[u8]) -> Option<GraphicContent> {
  if head.starts_with(b"%PDF") {
    Some(GraphicContent::Pdf)
  } else if is_postscript_head(head) {
    Some(GraphicContent::PostScript)
  } else if head.starts_with(b"\x89PNG\r\n\x1a\n")
    || head.starts_with(&[0xFF, 0xD8])
    || head.starts_with(b"GIF8")
    || head.starts_with(b"II*\0")
    || head.starts_with(b"MM\0*")
    || head.starts_with(b"BM")
    || (head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP"))
  {
    Some(GraphicContent::Raster)
  } else {
    None
  }
}

/// A PostScript head: a DSC `%!` or `%%` line, or a DOS EPS binary header (read by [`read_postscript_boxes`]).
fn is_postscript_head(head: &[u8]) -> bool {
  head.starts_with(b"%!") || head.starts_with(b"%%") || head.starts_with(b"\xc5\xd0\xd3\xc6")
}

/// The resolution [`pdftex_raster_resolution`] checks, as the file states it.
fn stated_raster_resolution(path: &str) -> Option<(f64, f64)> {
  use std::io::Read;
  let mut bytes = Vec::new();
  std::fs::File::open(path)
    .ok()?
    .take(1 << 18)
    .read_to_end(&mut bytes)
    .ok()?;
  if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
    // Chunks: length, type, data, CRC; `pHYs` precedes the first `IDAT`.
    let mut at = 8;
    while at + 8 <= bytes.len() {
      let len = u32::from_be_bytes(bytes[at..at + 4].try_into().ok()?) as usize;
      let kind = &bytes[at + 4..at + 8];
      let data = bytes.get(at + 8..at + 8 + len)?;
      match kind {
        b"pHYs" if len == 9 && data[8] == 1 => {
          let x = u32::from_be_bytes(data[0..4].try_into().ok()?) as f64;
          let y = u32::from_be_bytes(data[4..8].try_into().ok()?) as f64;
          return Some(((x * 0.0254).round(), (y * 0.0254).round()));
        },
        b"IDAT" | b"IEND" => return None,
        _ => at += 12 + len,
      }
    }
    None
  } else if bytes.starts_with(&[0xFF, 0xD8]) {
    jpeg_resolution_dpi(&bytes)
  } else {
    None
  }
}

/// A JPEG's density as pdfTeX's `read_jpg_info` reads it (pdftexdir/writejpg.c, TL 2025): only the segment right after
/// SOI counts. A JFIF `APP0` gives its density (unit 1 per inch; 2 per centimetre, `img_xres *= 2.54` truncated to an
/// int; any other unit none), a zero axis taking the other's value; an Exif `APP1` its IFD0 resolution
/// ([`exif_resolution_dpi`]); anything else, or Exif after a JFIF segment, none.
fn jpeg_resolution_dpi(bytes: &[u8]) -> Option<(f64, f64)> {
  let len = u16::from_be_bytes([*bytes.get(4)?, *bytes.get(5)?]) as usize;
  match bytes.get(2..4)? {
    [0xFF, 0xE0] => {
      let data = bytes.get(6..)?;
      if !data.starts_with(b"JFIF\0") {
        return None;
      }
      let x = u16::from_be_bytes([*data.get(8)?, *data.get(9)?]) as f64;
      let y = u16::from_be_bytes([*data.get(10)?, *data.get(11)?]) as f64;
      let (x, y) = match data[7] {
        1 => (x, y),
        2 => ((x * 2.54).trunc(), (y * 2.54).trunc()),
        _ => (0.0, 0.0),
      };
      Some(match (x, y) {
        (0.0, y) => (y, y),
        (x, 0.0) => (x, x),
        xy => xy,
      })
    },
    [0xFF, 0xE1] => {
      // `length = get_unsigned_pair(fp) - 2`, then the 5-byte signature.
      let data = bytes.get(6..6 + len.checked_sub(2)?)?;
      exif_resolution_dpi(data.strip_prefix(b"Exif\0")?)
    },
    _ => None,
  }
}

/// An Exif segment's resolution as writejpg.c's `read_APP1_Exif` reads it: the TIFF header after any NUL padding, IFD0's
/// `XResolution` (282) and `YResolution` (283) as an integer quotient, 72 when absent, times `ResolutionUnit` (296: 3
/// is per centimetre), truncated to an int; a malformed header gives none.
fn exif_resolution_dpi(data: &[u8]) -> Option<(f64, f64)> {
  let tiff = data.get(data.iter().position(|&b| b != 0)?..)?;
  let big = match tiff.get(..2)? {
    b"MM" => true,
    b"II" => false,
    _ => return None,
  };
  let read = |at: usize, n: usize| -> Option<u32> {
    let b = tiff.get(at..at + n)?;
    Some(b.iter().enumerate().fold(0u32, |v, (i, &byte)| {
      let shift = 8 * if big { n - 1 - i } else { i };
      v | (u32::from(byte) << shift)
    }))
  };
  if read(2, 2)? != 42 {
    return None;
  }
  let mut at = read(4, 4)? as usize;
  let fields = read(at, 2)?;
  at += 2;
  let (mut xres, mut yres, mut unit) = (72.0, 72.0, 1.0);
  // (`num`/`den` keep the last rational read, as the C does)
  let (mut num, mut den) = (0i32, 0i32);
  let mut value = 0u32;
  for _ in 0..fields {
    let (tag, kind) = (read(at, 2)?, read(at + 2, 2)?);
    let field = at + 8;
    match kind {
      1 | 7 => value = u32::from(*tiff.get(field)?),
      3 => value = read(field, 2)?,
      4 | 9 => value = read(field, 4)?,
      5 | 10 => {
        value = read(field, 4)?;
        num = read(value as usize, 4)? as i32;
        den = read(value as usize + 4, 4)? as i32;
      },
      _ => {},
    }
    match tag {
      282 if den != 0 => xres = f64::from(num.wrapping_div(den)),
      283 if den != 0 => yres = f64::from(num.wrapping_div(den)),
      296 if value == 2 => unit = 1.0,
      296 if value == 3 => unit = 2.54,
      _ => {},
    }
    at += 12;
  }
  Some(((xres * unit).trunc(), (yres * unit).trunc()))
}

/// A graphic's natural size as its file gives it: a raster's in pixels, a vector's (EPS/PS, PDF, SVG) a physical length
/// in pt.
enum Natural {
  Pixels(f64, f64),
  Points(f64, f64),
}

/// The natural size of the graphic file at `path`, read by its content, not its name (`None` when no reader sizes it).
fn natural_size(path: &Path, page: u32) -> Option<Natural> {
  match read_image_size(path) {
    Some(ImageSize::Pixels(w, h)) if w > 0 && h > 0 => Some(Natural::Pixels(w as f64, h as f64)),
    // Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #886): an EPS/PS BoundingBox is bp, as TeX reads it (graphics.sty
    // `\Gread@eps`; pdflatex through epstopdf), not pixels at `DPI` — Perl's Util/Image.pm:271 `$w * 72.27 / $dpi`
    // made a 40bp figure 28.908pt where latex makes it 40.15pt, and a `\psfig` panel row (OD #876) 72.27/100 of
    // its width (1106.2745 Figs 1-2, 7, 8, 10).
    Some(ImageSize::PostScriptBp(w, h)) => Some(Natural::Points(bp_to_pt(w), bp_to_pt(h))),
    // Not a raster or PostScript file (or one without a size): emulate pdfTeX and read the natural size from the
    // file itself. pdfTeX's built-in reader takes a PDF's CropBox (its default) or MediaBox, and an SVG's viewBox —
    // with NO external tool. (Perl-LaTeXML instead shells out to ImageMagick precisely because Image::Size can't
    // read PDF; even then it forces `pdf:use-cropbox` to match pdfTeX. So the faithful, self-contained move is
    // pdfTeX's, not Perl's.) `natural_size_pt` shares the same CropBox→MediaBox reader as
    // `LaTeXML::Post::Graphics`.
    _ => natural_size_pt(path, page).map(|(w, h)| Natural::Points(w, h)),
  }
}

/// The files among `files` (in TeX's order, `in_graphics_type_order`) that can be the graphic: first the one TeX takes,
/// which the box measures and post draws, then its stand-ins. A file no reader sizes (an empty PDF) gives way to a sized
/// one, with a Warning, once a file, when `warn`; one that is no graphic (`grid.pdf_tex`, 1907.12308) is only taken alone.
pub fn graphic_files(
  files: impl IntoIterator<Item = PathBuf>,
  options: &str,
  warn: bool,
) -> Vec<PathBuf> {
  let files: Vec<PathBuf> = files
    .into_iter()
    .filter(|file| crate::util::pathname::read_allowed(&file.to_string_lossy()) && file.is_file())
    .collect();
  let named = files.first().cloned();
  let (graphics, others): (Vec<PathBuf>, Vec<PathBuf>) =
    files.into_iter().partition(|file| is_graphic(file));
  let mut files = if graphics.is_empty() {
    others
  } else {
    graphics
  };
  if files.len() > 1 {
    let page = graphicx_page(options);
    let sized = files
      .iter()
      .position(|file| natural_size(file, page).is_some());
    files[..=sized.unwrap_or(0)].rotate_right(1);
  }
  if warn
    && let (Some(named), Some(shown)) = (named, files.first())
    && named != *shown
  {
    let given = s!("graphic_gave_way:{}", named.display());
    if !state::lookup_bool(&given) {
      state::assign_value(&given, true, Some(state::Scope::Global));
      Warn!(
        "unexpected",
        "image",
        s!(
          "no size can be read from {}; {} is shown in its place",
          named.display(),
          shown.display()
        )
      );
    }
  }
  files
}

/// Whether `file` is a graphic, by its name or, under any other name (MetaPost's `fig.1`, a `.foo` declared by
/// `\DeclareGraphicsRule`), by its first bytes. TeX's own comments open with `%%` or `%!TEX` too (a `.pgf`, a `.tex`, a
/// `.bb`): under a foreign name only `%!PS`, a bare `%!` or a DOS EPS header is PostScript.
pub fn is_graphic(file: &Path) -> bool {
  is_graphics_type(file)
    || file_head(file).is_some_and(|head| match content_of_head(&head) {
      Some(GraphicContent::PostScript) => [&b"%!PS"[..], b"%!\n", b"%!\r", b"\xc5\xd0\xd3\xc6"]
        .iter()
        .any(|start| head.starts_with(start)),
      content => content.is_some(),
    })
}

/// Whether the name of `file` says a graphics type: an extension a driver or post reads, or none at all.
pub fn is_graphics_type(file: &Path) -> bool {
  const POST_TYPES: [&str; 4] = ["epsi", "epsf", "postscript", "ai"];
  file.extension().is_none_or(|ext| {
    has_graphics_extension(&file.to_string_lossy())
      || POST_TYPES.iter().any(|t| ext.eq_ignore_ascii_case(t))
  })
}

/// The first of [`graphic_files`] among `candidates` (comma-joined, resolved against `source_dir`).
fn shown_graphic(candidates: &str, source_dir: &str, options: &str, warn: bool) -> Option<PathBuf> {
  let files = candidates
    .split(',')
    .map(str::trim)
    .filter(|candidate| !candidate.is_empty())
    .map(|candidate| resolve_candidate(candidate, source_dir));
  graphic_files(files, options, warn).into_iter().next()
}

/// [`natural_size`] of the graphic `candidates` show ([`shown_graphic`], with its Warning), and its file.
fn shown_natural_size(
  candidates: &str,
  source_dir: &str,
  options: &str,
) -> Option<(Natural, PathBuf)> {
  let path = shown_graphic(candidates, source_dir, options, true)?;
  natural_size(&path, graphicx_page(options)).map(|natural| (natural, path))
}

/// The page graphicx's `page=N` names, 1 without it: the page pdfTeX sizes (graphicx.sty `\Gin@page`).
fn graphicx_page(options: &str) -> u32 {
  parse_graphicx_options(options)
    .iter()
    .find_map(|op| match op {
      GraphicxOp::Page(page) => Some(*page),
      _ => None,
    })
    .unwrap_or(1)
}

/// The bounding boxes of the first of `candidates` (comma-joined, as [`image_candidates`] gives them) that is a
/// PostScript file with one ([`read_postscript_boxes`]).
pub fn postscript_boxes_of_candidates(candidates: &str) -> Option<PostScriptBoxes> {
  let source_dir = state::lookup_string("SOURCEDIRECTORY");
  candidates.split(',').map(str::trim).find_map(|candidate| {
    let path = resolve_candidate(candidate, &source_dir);
    (!candidate.is_empty() && crate::util::pathname::read_allowed(&path.to_string_lossy()))
      .then(|| read_postscript_boxes(&path))
      .flatten()
      .filter(|boxes| boxes.bounding_box.or(boxes.hires_bounding_box).is_some())
  })
}

/// Whether `candidates` show a PostScript file that states no box, or an empty one ([`read_postscript_size_bp`]): only
/// its caller's corners say what to draw.
pub fn is_postscript_without_size(candidates: &str) -> bool {
  let source_dir = state::lookup_string("SOURCEDIRECTORY");
  shown_graphic(candidates, &source_dir, "", false).is_some_and(|path| {
    graphic_content(&path) == Some(GraphicContent::PostScript)
      && read_postscript_size_bp(&path).is_none()
  })
}

/// The property `image_graphicx_sizer` marks a graphic's box with: its size is the image's under its keys, as
/// pdfTeX's, not a box of its arguments, nor of keys it does not apply
/// ([`graphicx_options_sized`]).
pub const IMAGE_SIZED: &str = "image_sized";

/// Perl: `image_graphicx_sizer($whatsit)` (Util::Image L259-272).
///
/// Reads image dimensions from `candidates`, applies the `options` string
/// (graphicx keyvals: width/height/totalheight/scale/keepaspectratio) and
/// writes back `cached_width`, `cached_height`, `cached_depth` on the
/// whatsit so downstream getSize() consumers (pgf, tikz) see the correct
/// box dimensions.
pub fn image_graphicx_sizer(whatsit: &mut Whatsit) { size_graphic(whatsit, None) }

/// [`image_graphicx_sizer`] on the natural width and height (in pt) that the caller states, not the file's: `\epsfbox`'s
/// corners, or its default for a file without a box.
pub fn image_sizer_on_box(whatsit: &mut Whatsit, width: f64, height: f64) {
  size_graphic(whatsit, Some((width, height)));
}

fn size_graphic(whatsit: &mut Whatsit, stated: Option<(f64, f64)>) {
  let candidates = whatsit
    .get_property("candidates")
    .map(|c| c.to_string())
    .unwrap_or_default();
  let options = whatsit
    .get_property("options")
    .map(|c| c.to_string())
    .unwrap_or_default();

  let source_dir = state::lookup_string("SOURCEDIRECTORY");
  let natural = match stated {
    Some((width, height)) => Some((Natural::Points(width, height), PathBuf::new())),
    None => shown_natural_size(&candidates, &source_dir, &options),
  };

  let (nw_pt, nh_pt) = match natural {
    // Beyond Perl (OXIDIZED_DESIGN_DIVERGENCES #1188): a raster is as long as pdfTeX sets it, its pixels at its own
    // density, else at `\pdfimageresolution` (72 dpi: a densityless 200 px PNG is 200bp), not at Perl's `$DPI = 100`
    // (Util/Image.pm:37, :271).
    Some((Natural::Pixels(w, h), path)) => {
      // pdftex.def's `\Gread@@pdftex` reads a file by `\pdfximage` once and reuses it (`\csname <file>
      // image\Gin@attr@hash\endcsname`), so pdfTeX warns about its resolution at the first inclusion only; the hash's
      // `:D[<decode>]` and `:I` (interpolate) make another read. (Its page and pagebox parts read a raster once.)
      let path = path.to_string_lossy();
      // graphicx.sty:101-103 `decodearray` sets `\Gin@decode`; :119-120 `interpolate` goes through `\Gin@boolkey`
      // (:137-138): lowercased, empty is true, `true`/`false` set it, any other value names no macro and changes nothing.
      let (mut decode, mut interpolate) = ("", false);
      for opt in options.split(',') {
        let (key, value) = opt
          .split_once('=')
          .map_or((opt.trim(), None), |(k, v)| (k.trim(), Some(v.trim())));
        match (key, value) {
          ("decodearray", Some(v)) => {
            decode = v
              .strip_prefix('{')
              .and_then(|v| v.strip_suffix('}'))
              .unwrap_or(v)
              .trim();
          },
          ("interpolate", None) => interpolate = true,
          ("interpolate", Some(v)) => match v.to_lowercase().as_str() {
            "" | "true" => interpolate = true,
            "false" => interpolate = false,
            _ => {},
          },
          _ => {},
        }
      }
      let decode = if decode.is_empty() {
        String::new()
      } else {
        s!(":D[{decode}]")
      };
      let read = s!(
        "Gin_image_read:{path}{decode}{}",
        if interpolate { ":I" } else { "" }
      );
      let first = !state::lookup_bool(&read);
      state::assign_value(&read, true, Some(state::Scope::Global));
      let (x, y) = graphic_dpi(&path, (w, h), first);
      (w * 72.27 / x, h * 72.27 / y)
    },
    Some((Natural::Points(w, h), _)) => (w, h),
    None => {
      // Whatever we decide, we MUST set `cached_width`: without it, `compute_size`
      // falls through to summing the whatsit's ARGUMENT boxes — and one of them is
      // the Semiverbatim *filename* — so a bare `arrange_panels` would wrap figure
      // rows by path length (arXiv:2409.16471 fig 2: 12 uniform 0.245\textwidth
      // panels split 3/3/2/3/1 by filename, not 3 rows of 4).
      //
      // Last resort — a PDF whose page box is buried in a compressed object stream
      // (where pdfTeX's full parser would still succeed but our byte reader can't),
      // or an unreadable SVG. Honor an EXPLICIT `width=`/`height=` request (the
      // display size LaTeXML already emits), else 0 (Perl-without-ImageMagick
      // parity). Still set `cached_width` so the filename is never summed.
      let mut ew: Option<Dimension> = None;
      let mut eh: Option<Dimension> = None;
      for opt in options.split(',') {
        let opt = opt.trim();
        if let Some(val) = opt.strip_prefix("width=") {
          ew = <Dimension as std::str::FromStr>::from_str(val.trim()).ok();
        } else if let Some(val) = opt.strip_prefix("height=") {
          eh = <Dimension as std::str::FromStr>::from_str(val.trim()).ok();
        } else if let Some(val) = opt.strip_prefix("totalheight=") {
          eh = <Dimension as std::str::FromStr>::from_str(val.trim()).ok();
        }
      }
      whatsit.set_property("cached_width", Stored::Dimension(ew.unwrap_or_default()));
      whatsit.set_property("cached_height", Stored::Dimension(eh.unwrap_or_default()));
      whatsit.set_property("cached_depth", Stored::Dimension(Dimension::default()));
      whatsit.set_property(IMAGE_SIZED, Stored::Bool(graphicx_options_sized(&options)));
      return;
    },
  };
  // pdfTeX/graphics.sty box sizing in pt (verified against `\the\wd` under pdflatex): with an explicit `width=`, the
  // box width IS the request and the natural size only fills in the height via the aspect ratio.
  let ops = graphicx_ops_of_candidates(&options, &candidates, &source_dir);
  let (bw, bh) = graphicx_box_pt(nw_pt, nh_pt, &ops);
  whatsit.set_property("cached_width", Stored::Dimension(bw));
  whatsit.set_property("cached_height", Stored::Dimension(bh));
  whatsit.set_property("cached_depth", Stored::Dimension(Dimension::default()));
  whatsit.set_property(IMAGE_SIZED, Stored::Bool(graphicx_options_sized(&options)));
}

/// Run a fallible I/O op, retrying on a *transient* lock. On Windows a
/// just-written file — a figure the converter emitted a moment ago, or a test
/// fixture — can be momentarily locked by another handle (antivirus real-time
/// scanning of the fresh file, or Windows' stricter default file sharing). A
/// bare `op().ok()?` would turn that into a silent `None`, and a figure would
/// reach the engine at 0x0.
///
/// A genuine `NotFound` is not a lock, so it fails fast. Every *other* error is
/// treated as possibly-transient and retried with a widening backoff up to
/// ~0.5 s total. The fresh-file lock usually surfaces as `PermissionDenied`
/// (`ERROR_SHARING_VIOLATION`), but under heavy parallel load (a full `cargo
/// test` with antivirus active) it has shown other kinds and needed longer than
/// a few ms to clear — so this deliberately retries broadly rather than gating on
/// one `ErrorKind`. A permanently-unreadable path pays the full budget once and
/// then fails; the happy path (Ok on the first try) pays nothing.
fn with_transient_retry<T>(mut op: impl FnMut() -> std::io::Result<T>) -> Option<T> {
  let mut tries = 0u32;
  loop {
    match op() {
      Ok(v) => return Some(v),
      Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
      Err(_) if tries < 10 => {
        tries += 1;
        std::thread::sleep(std::time::Duration::from_millis(u64::from(tries) * 10));
      },
      Err(_) => return None,
    }
  }
}

/// [`std::fs::read`] with the transient-lock retry of [`with_transient_retry`].
fn read_file_resilient(path: &Path) -> Option<Vec<u8>> {
  with_transient_retry(|| std::fs::read(path))
}

/// [`std::fs::File::open`] with the transient-lock retry of
/// [`with_transient_retry`]. Only the open races with the scanner/writer; reads
/// on the returned handle do not, so callers keep their streaming reads.
fn open_file_resilient(path: &Path) -> Option<std::fs::File> {
  with_transient_retry(|| std::fs::File::open(path))
}

/// Read image dimensions (width, height) in pixels from a file.
/// Supports PNG, JPEG, and EPS (PostScript BoundingBox, its bp rounded to whole units).
///
/// This is a narrow replacement for `Image::Size::imgsize` (Perl
/// `image_size` at Util::Image L86-97). Only a few formats are needed
/// for typical arXiv graphics inclusions — anything else returns `None`
/// so the caller skips sizing (mirroring Perl's `return unless $w`).
pub fn read_image_dimensions(path: &Path) -> Option<(u32, u32)> {
  read_image_size(path).map(|size| match size {
    ImageSize::Pixels(w, h) => (w, h),
    ImageSize::PostScriptBp(w, h) => (w.round() as u32, h.round() as u32),
  })
}

/// What [`read_image_size`] measures: a raster's pixel count, or a PostScript file's bounding box in bp — a physical
/// size, which needs no resolution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImageSize {
  /// A PNG's or JPEG's width and height in pixels.
  Pixels(u32, u32),
  /// An EPS/PS file's `%%BoundingBox` width and height in bp ([`read_postscript_size_bp`]).
  PostScriptBp(f64, f64),
}

/// The size of a PNG, JPEG or EPS/PS file, sniffed from its header ([`ImageSize`]), read once per path and conversion.
pub fn read_image_size(path: &Path) -> Option<ImageSize> {
  IMAGE_DIMENSIONS_MEMO.with(|m| {
    if let Some(hit) = m.borrow().get(path) {
      return *hit;
    }
    let value = read_image_size_uncached(path);
    m.borrow_mut().insert(path.to_path_buf(), value);
    value
  })
}

// Per-thread memos of the on-disk size reads, keyed by path and cleared per
// conversion (`clear_image_size_memo`, beside the kpsewhich memo). pdfTeX
// reads an image file's box ONCE and shares the XObject across every
// `\includegraphics` of it (`page=N` selects a page of the read resource);
// without the memo every inclusion re-read the file — hwemoji's manual
// includes its 6.7 MB, 3,677-page `hwemoji-assets.pdf` ~7,800 times through
// `\hwemoji@insert` (hwemoji.sty:11), three reads each, and timed out at
// 420 s once #230 let the asset resolve (2 s before). Guards: `sizing_characterization_tests::*_is_read_once`, one a
// memo; `cluster_package_guards::graphics_asset_memo::repeated_inclusions_of_one_asset_all_show_it`, the document.
type SizeMemo<T, K = PathBuf> = std::cell::RefCell<rustc_hash::FxHashMap<K, Option<T>>>;
std::thread_local! {
  static IMAGE_DIMENSIONS_MEMO: SizeMemo<ImageSize> =
    std::cell::RefCell::new(rustc_hash::FxHashMap::default());
  static PDF_PAGE_BOX_MEMO: SizeMemo<PageBox, (PathBuf, u32)> =
    std::cell::RefCell::new(rustc_hash::FxHashMap::default());
}

/// Clear the per-thread image size memos. Called at the start of every
/// conversion, beside `clear_kpsewhich_memo`: a long-lived worker thread
/// converts many papers, and a file may change between them.
pub fn clear_image_size_memo() {
  IMAGE_DIMENSIONS_MEMO.with(|m| m.borrow_mut().clear());
  PDF_PAGE_BOX_MEMO.with(|m| m.borrow_mut().clear());
  PDF_PAGE_COUNT_MEMO.with(|m| m.borrow_mut().clear());
}

fn read_image_size_uncached(path: &Path) -> Option<ImageSize> {
  use std::io::Read;
  let mut file = open_file_resilient(path)?;
  let mut header = [0u8; 32];
  file.read_exact(&mut header).ok()?;

  // PNG: signature + IHDR chunk
  if &header[0..8] == b"\x89PNG\r\n\x1a\n" {
    let width = u32::from_be_bytes([header[16], header[17], header[18], header[19]]);
    let height = u32::from_be_bytes([header[20], header[21], header[22], header[23]]);
    return Some(ImageSize::Pixels(width, height));
  }

  // JPEG: the frame header (SOF) gives the size; walk the segments to it,
  // seeking past each one rather than reading the file.
  if header[0] == 0xFF && header[1] == 0xD8 {
    return read_jpeg_frame_size(&mut file).map(|(w, h)| ImageSize::Pixels(w, h));
  }

  // EPS: PostScript BoundingBox comment, in bp (1bp = 1/72"), or a binary preview header.
  if is_postscript_head(&header) {
    let (w, h) = read_postscript_size_bp(path)?;
    return Some(ImageSize::PostScriptBp(w, h));
  }

  None
}

/// A PostScript file's size in bp, as TeX reads it: the `%%BoundingBox`, graphics.sty's `\Gread@eps` reading
/// (`\Gread@BBox`, graphics.sty:52, read at :365-399; the `hiresbb` option, :56-57, aside) and epstopdf's, which
/// pdflatex then reads as the page; a
/// `%%HiResBoundingBox` only when there is no `%%BoundingBox` (where TeX finds no size at all), as post reads the file
/// (latexml_post graphics.rs `read_postscript_bounding_box_full`). `None` for an empty box. Until 78z the high-resolution
/// box came first, rounded: a file with `%%BoundingBox: 0 0 200 100` and `%%HiResBoundingBox: 0.4 0.3 199.3 99.4` was
/// 199bp x 99bp where latex and pdflatex make it 200.75pt x 100.375pt; hep-ex0703011's `eeggmet.eps` carries a stale
/// full-page `%%HiResBoundingBox` (612x792) beside its 540x522 `%%BoundingBox`.
pub fn read_postscript_size_bp(path: &Path) -> Option<(f64, f64)> {
  let boxes = read_postscript_boxes(path)?;
  let (llx, lly, urx, ury) = boxes.bounding_box.or(boxes.hires_bounding_box)?;
  let (w, h) = ((urx - llx).max(0.0), (ury - lly).max(0.0));
  (w > 0.0 && h > 0.0).then_some((w, h))
}

/// Parse `"llx lly urx ury"` from a BoundingBox comment body.
pub fn parse_bbox(rest: &str) -> Option<(f64, f64, f64, f64)> {
  let mut it = rest.split_whitespace();
  let llx = it.next()?.parse::<f64>().ok()?;
  let lly = it.next()?.parse::<f64>().ok()?;
  let urx = it.next()?.parse::<f64>().ok()?;
  let ury = it.next()?.parse::<f64>().ok()?;
  Some((llx, lly, urx, ury))
}

/// The DSC bounding-box comments of a PostScript file (Adobe DSC 3.0:
/// `%%BoundingBox:`, `%%HiResBoundingBox:`, `(atend)`), as `(llx, lly, urx, ury)`
/// in bp.
///
/// A comment line is ASCII, but its neighbours need not be text: a Latin-1
/// `%%Title`, a binary preview, a multi-byte character cut at the window's
/// edge. So the file is scanned as bytes, in lines ending at CR, LF or CRLF.
/// Only the header window (the first 32 KB, `PS_COMMENT_WINDOW`) is read, and
/// the trailer window too when the box is deferred with `(atend)`. The first
/// `%%BoundingBox:` line decides, as in graphics.sty (`\Gread@eps`, 391-399)
/// and epstopdf; after `(atend)` the trailer's last box wins, as DSC and
/// graphics.sty read it. Comments inside an embedded document
/// (`%%BeginDocument` .. `%%EndDocument`) are its own, not the file's, and are
/// skipped. A DOS EPS binary header (`C5 D0 D3 C6`, then the PostScript
/// section's offset and length, little-endian) is followed to its PostScript
/// section. pdflatex (through epstopdf) sizes a Latin-1, a CR-only, an
/// `(atend)` and a DOS EPS alike; repro `graphics-tikz/eps_bounding_box_bytes.tex`.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct PostScriptBoxes {
  pub bounding_box:       Option<(f64, f64, f64, f64)>,
  pub hires_bounding_box: Option<(f64, f64, f64, f64)>,
}

/// How much of a PostScript file's head (and, for `(atend)`, its tail) is read.
const PS_COMMENT_WINDOW: u64 = 32 * 1024;

/// See [`PostScriptBoxes`]; `None` when the file cannot be read.
pub fn read_postscript_boxes(path: &Path) -> Option<PostScriptBoxes> {
  use std::io::{Read, Seek, SeekFrom};
  let mut file = open_file_resilient(path)?;
  let file_len = file.metadata().ok()?.len();
  let mut dos = [0u8; 12];
  let dos_len = file.read(&mut dos).ok()?;
  let (start, end) = if dos_len == 12 && dos.starts_with(b"\xc5\xd0\xd3\xc6") {
    let offset = u64::from(u32::from_le_bytes([dos[4], dos[5], dos[6], dos[7]]));
    let length = u64::from(u32::from_le_bytes([dos[8], dos[9], dos[10], dos[11]]));
    (
      offset.min(file_len),
      offset.saturating_add(length).min(file_len),
    )
  } else {
    (0, file_len)
  };
  let mut window = |from: u64, to: u64| -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    (&mut file).take(to - from).read_to_end(&mut bytes).ok()?;
    Some(bytes)
  };
  let mut boxes = PostScriptBoxes::default();
  let mut atend = false;
  let mut seen_box = false;
  let mut depth = 0usize;
  for line in dsc_lines(&window(start, (start + PS_COMMENT_WINDOW).min(end))?) {
    if line.starts_with(b"%%BeginDocument") {
      depth += 1;
      continue;
    }
    if line.starts_with(b"%%EndDocument") {
      depth = depth.saturating_sub(1);
      continue;
    }
    if depth > 0 {
      continue;
    }
    if let Some(rest) = line.strip_prefix(b"%%BoundingBox:") {
      // A line that reads as no box is passed over (epstopdf's value match).
      if !seen_box {
        if rest.trim_ascii() == b"(atend)" {
          seen_box = true;
          atend = true;
        } else if let Some(bbox) = parse_bbox_bytes(rest) {
          seen_box = true;
          boxes.bounding_box = Some(bbox);
        }
      }
    } else if let Some(rest) = line.strip_prefix(b"%%HiResBoundingBox:")
      && boxes.hires_bounding_box.is_none()
    {
      boxes.hires_bounding_box = parse_bbox_bytes(rest);
    }
  }
  if atend {
    // The trailer is at the file's top level: read backwards, an
    // `%%EndDocument` opening an embedded document, its `%%BeginDocument`
    // closing it.
    let tail = window(end.saturating_sub(PS_COMMENT_WINDOW).max(start), end)?;
    let mut depth = 0usize;
    for line in dsc_lines(&tail).collect::<Vec<_>>().into_iter().rev() {
      if line.starts_with(b"%%EndDocument") {
        depth += 1;
      } else if line.starts_with(b"%%BeginDocument") {
        depth = depth.saturating_sub(1);
      } else if depth == 0
        && let Some(rest) = line.strip_prefix(b"%%BoundingBox:")
        && let Some(bbox) = parse_bbox_bytes(rest)
      {
        boxes.bounding_box = Some(bbox);
        break;
      }
    }
  }
  Some(boxes)
}

/// The lines of `bytes`, split at CR or LF, leading blanks trimmed.
fn dsc_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
  bytes
    .split(|&b| b == b'\n' || b == b'\r')
    .map(<[u8]>::trim_ascii_start)
}

fn parse_bbox_bytes(rest: &[u8]) -> Option<(f64, f64, f64, f64)> {
  parse_bbox(std::str::from_utf8(rest.trim_ascii()).ok()?)
}

/// The size of a JPEG's first frame, `(width, height)` in pixels, from its SOF
/// segment (ITU T.81 B.2.2: `FFCn`, length, precision, height, width). The
/// segments before it are skipped by their lengths; the entropy-coded data
/// after SOS (`FFDA`) is never read.
fn read_jpeg_frame_size(file: &mut std::fs::File) -> Option<(u32, u32)> {
  use std::io::{BufReader, Read, Seek, SeekFrom};
  let mut reader = BufReader::new(file);
  reader.seek(SeekFrom::Start(2)).ok()?;
  let mut byte = [0u8; 1];
  loop {
    reader.read_exact(&mut byte).ok()?;
    if byte[0] != 0xFF {
      return None;
    }
    // Fill bytes: any number of FF before the marker code.
    let marker = loop {
      reader.read_exact(&mut byte).ok()?;
      if byte[0] != 0xFF {
        break byte[0];
      }
    };
    match marker {
      // Stand-alone markers carry no length.
      0x01 | 0xD0..=0xD7 => continue,
      // SOS or EOI before any frame: no size.
      0xDA | 0xD9 => return None,
      _ => {},
    }
    let mut length = [0u8; 2];
    reader.read_exact(&mut length).ok()?;
    let length = i64::from(u16::from_be_bytes(length));
    // SOF markers: 0xC0-0xCF (except 0xC4 DHT, 0xC8 JPG, 0xCC DAC)
    if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
      let mut frame = [0u8; 5];
      reader.read_exact(&mut frame).ok()?;
      let height = u32::from(u16::from_be_bytes([frame[1], frame[2]]));
      let width = u32::from(u16::from_be_bytes([frame[3], frame[4]]));
      return Some((width, height));
    }
    if length < 2 {
      return None;
    }
    reader.seek_relative(length - 2).ok()?;
  }
}

/// Resolve an `image_candidates` entry to a filesystem path, relative to the
/// document's `SOURCEDIRECTORY` when the candidate isn't already absolute.
fn resolve_candidate(candidate: &str, source_dir: &str) -> PathBuf {
  if Path::new(candidate).is_absolute() {
    PathBuf::from(candidate)
  } else if !source_dir.is_empty() {
    PathBuf::from(source_dir).join(candidate)
  } else {
    PathBuf::from(candidate)
  }
}

/// Natural (unscaled) size of a graphic in TeX points, read the way pdfTeX
/// reads it — with no external tool: a PDF's CropBox (default) / MediaBox, or an
/// SVG's width/height / viewBox. `None` for formats the raster readers already
/// handle, or when the geometry can't be recovered (e.g. a PDF whose page box is
/// hidden inside a compressed object stream).
fn natural_size_pt(path: &Path, page: u32) -> Option<(f64, f64)> {
  if let Some((w_bp, h_bp)) = read_pdf_page(path, page).map(PageBox::size) {
    return Some((bp_to_pt(w_bp), bp_to_pt(h_bp)));
  }
  read_svg_size_pt(path)
}

/// bp (PostScript big point, 1/72") → TeX pt (1/72.27").
fn bp_to_pt(bp: f64) -> f64 { bp * 72.27 / 72.0 }

/// The figure's TRUE natural (typeset) size in TeX pt, for the VECTOR formats
/// whose intrinsic size is a real physical dimension: a PDF page box, an EPS/PS
/// `%%BoundingBox` (both bp), or an SVG's lengths/viewBox. `None` for raster
/// formats — a pixel count is not a physical size without a DPI — and when the
/// geometry can't be recovered.
///
/// For a vector format this is the natural size `image_graphicx_sizer` gives the
/// box (since 78z an EPS/PS one too, OXIDIZED_DESIGN_DIVERGENCES #886), read by
/// the same reader (`natural_size`, by the file's content); for a raster it is
/// `None`, though the sizer's box is its pixels at their density (#1188): the em
/// path stays gated to vector figures (FIGURE_MODEL.md batch FRACTION widens it).
/// This function is the size a browser should reproduce, used for the
/// font-relative (`em`) sizing of natural-size figure inclusions (#562). Pure
/// Rust, no external tool.
pub fn natural_display_size_pt(path: &Path) -> Option<(f64, f64)> {
  match natural_size(path, 1)? {
    Natural::Points(w, h) => Some((w, h)),
    Natural::Pixels(..) => None,
  }
}

/// [`natural_display_size_pt`] of the candidate the box is sized from
/// (`shown_natural_size` of the `<ltx:graphics candidates=…>` attribute,
/// resolved against `source_dir`), `None` when that one is a raster — so a `q.png`
/// before a `q.eps` gives no `em` size, as any raster does, rather than the
/// eps's size for the png pdflatex prints (review rev78z finding 1).
pub fn natural_display_size_pt_of_candidates(
  candidates: &str,
  source_dir: &str,
) -> Option<(f64, f64)> {
  natural_display_size_pt_under(candidates, source_dir, "")
}

/// [`natural_display_size_pt_of_candidates`] of the page that graphicx's `options` name.
pub fn natural_display_size_pt_under(
  candidates: &str,
  source_dir: &str,
  options: &str,
) -> Option<(f64, f64)> {
  match shown_natural_size(candidates, source_dir, options)?.0 {
    Natural::Points(w, h) => Some((w, h)),
    Natural::Pixels(..) => None,
  }
}

/// pt (f64) → `Dimension` (scaled points).
fn pt_to_dim(pt: f64) -> Dimension { Dimension::new((pt * 65536.0).round() as i64) }

/// Apply graphicx `width`/`height`/`totalheight`/`scale`/`keepaspectratio` to a
/// natural (pt) size, matching pdfTeX/graphics.sty box sizing. Verified against
/// `\the\wd` under pdflatex: an explicit `width=` sets the box width outright,
/// the natural size only supplying the missing dimension via the aspect ratio.
fn graphicx_box_pt(nw: f64, nh: f64, ops: &[GraphicxOp]) -> (Dimension, Dimension) {
  // The same algebra as the pixel branch, in pt and without quantization:
  // options arrive in bp, and 1bp = 72.27/72 pt. Rounding a typeset box to a
  // whole device pixel — which is what the pixel branch's `ceil` amounts to —
  // would throw away four digits of a TeX dimension for nothing.
  let (bw, bh) = apply_graphicx_ops(nw, nh, ops, 72.27 / 72.0, false);
  (pt_to_dim(bw), pt_to_dim(bh))
}

/// Read the box (width, height) of a PDF's page `page` (from 1) in bp as pdfTeX sizes the image: its CropBox within its MediaBox,
/// its sides exchanged where `/Rotate` lays the page on its side (pdftex.web:34476 `scale_image`; 2602.04609 Fig. 2).
/// Pure Rust, no external tool. Shared with `LaTeXML::Post::Graphics`.
pub fn read_pdf_page_box(path: &Path, page: u32) -> Option<(f64, f64)> {
  read_pdf_page(path, page).map(PageBox::size)
}

/// That page box as its corners `[llx, lly, urx, ury]` in bp — what pdfTeX's `\pdfximagebbox` reports for an image, of
/// the page before it is rotated (pdftex.web:11416).
pub fn read_pdf_page_box_corners(path: &Path, page: u32) -> Option<[f64; 4]> {
  read_pdf_page(path, page).map(|page| page.corners)
}

fn read_pdf_page(path: &Path, page: u32) -> Option<PageBox> {
  PDF_PAGE_BOX_MEMO.with(|m| {
    let key = (path.to_path_buf(), page);
    if let Some(hit) = m.borrow().get(&key) {
      return *hit;
    }
    let value = read_file_resilient(path)
      .and_then(|bytes| page_box(&bytes, page).or_else(|| first_box_in_file(&bytes)));
    m.borrow_mut().insert(key, value);
    value
  })
}

/// Where the page tree cannot be followed (a damaged or encrypted file, a first `/Kids` entry without a page): the first
/// CropBox of the file, else its first MediaBox, in the raw bytes, then in the object streams.
fn first_box_in_file(bytes: &[u8]) -> Option<PageBox> {
  let first =
    |bytes: &[u8]| parse_pdf_box(bytes, b"/CropBox").or_else(|| parse_pdf_box(bytes, b"/MediaBox"));
  let corners = first(bytes).or_else(|| first(&inflate_object_streams(bytes)?))?;
  Some(PageBox { corners, sideways: false })
}

/// The page count of a PDF, as pdfTeX's `\pdflastximagepages` reports it
/// after `\pdfximage`: the root `/Type /Pages` node's `/Count`. Without a
/// full parser, the root is the `/Pages` dictionary with the LARGEST `/Count`
/// (intermediate nodes count only their subtree); raw bytes first, then the
/// inflated object streams (PDF 1.5+, see [`read_pdf_page_box`]). A PDF with
/// no `/Pages` dictionary at all falls back to counting `/Type /Page` objects.
pub fn read_pdf_page_count(path: &Path) -> Option<u32> {
  PDF_PAGE_COUNT_MEMO.with(|m| {
    if let Some(hit) = m.borrow().get(path) {
      return *hit;
    }
    let value = read_pdf_page_count_uncached(path);
    m.borrow_mut().insert(path.to_path_buf(), value);
    value
  })
}

std::thread_local! {
  static PDF_PAGE_COUNT_MEMO: SizeMemo<u32> =
    std::cell::RefCell::new(rustc_hash::FxHashMap::default());
}

fn read_pdf_page_count_uncached(path: &Path) -> Option<u32> {
  let bytes = read_file_resilient(path)?;
  if let Some(n) = max_pages_count(&bytes) {
    return Some(n);
  }
  let inflated = inflate_object_streams(&bytes);
  if let Some(content) = inflated.as_deref()
    && let Some(n) = max_pages_count(content)
  {
    return Some(n);
  }
  let pages = count_page_objects(&bytes) + inflated.as_deref().map_or(0, count_page_objects);
  if pages > 0 { Some(pages) } else { None }
}

/// The largest `/Count N` of a `/Type /Pages` dictionary. From each
/// `/Type /Pages` (with or without the space) scan forward to the `/Count` at
/// the dictionary's own brace depth — a nested `/Resources << … >>` before it
/// must not end the search — stopping at the dictionary's closing `>>`.
fn max_pages_count(content: &[u8]) -> Option<u32> {
  let mut best: Option<u32> = None;
  for key in [&b"/Type /Pages"[..], b"/Type/Pages"] {
    for at in memchr::memmem::find_iter(content, key) {
      let start = at + key.len();
      let mut depth = 0i32;
      let mut i = start;
      while i < content.len() {
        let rest = &content[i..];
        if rest.starts_with(b"<<") {
          depth += 1;
          i += 2;
          continue;
        }
        if rest.starts_with(b">>") {
          if depth == 0 {
            break;
          }
          depth -= 1;
          i += 2;
          continue;
        }
        if depth == 0 && rest.starts_with(b"/Count") {
          if let Some(n) = leading_u32(trim_start_pdf_whitespace(&rest[6..])) {
            best = Some(best.map_or(n, |b| b.max(n)));
          }
          break;
        }
        i += 1;
      }
    }
  }
  best
}

fn count_page_objects(content: &[u8]) -> u32 {
  let mut n = 0;
  for key in [&b"/Type /Page"[..], b"/Type/Page"] {
    for at in memchr::memmem::find_iter(content, key) {
      // `/Page` followed by a delimiter, not `/Pages`.
      if content.get(at + key.len()) != Some(&b's') {
        n += 1;
      }
    }
  }
  n
}

/// PDF's white-space characters: NUL, HT, LF, FF, CR and SP (ISO 32000-1
/// §7.2.2, Table 1). They separate an array's numbers; nothing else does — a
/// non-ASCII space next to a digit (a UTF-8 NBSP) is not one, where the earlier
/// reading of a UTF-8 copy split on any Unicode white space.
pub(super) fn is_pdf_whitespace(b: u8) -> bool {
  matches!(b, 0 | b'\t' | b'\n' | 0x0c | b'\r' | b' ')
}

pub(super) fn trim_start_pdf_whitespace(bytes: &[u8]) -> &[u8] {
  let skip = bytes.iter().take_while(|&&b| is_pdf_whitespace(b)).count();
  &bytes[skip..]
}

/// The run of ASCII digits `bytes` opens with, as a `u32`.
fn leading_u32(bytes: &[u8]) -> Option<u32> {
  let len = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
  std::str::from_utf8(&bytes[..len]).ok()?.parse().ok()
}

/// The first `limit` inflated bytes of the zlib data `bytes` opens with; a truncated or damaged stream yields the bytes
/// decoded before the error.
pub(super) fn inflate(bytes: &[u8], limit: u64) -> Vec<u8> {
  use std::io::Read;
  let mut out = Vec::new();
  let _ = flate2::bufread::ZlibDecoder::new(bytes)
    .take(limit)
    .read_to_end(&mut out);
  out
}

/// Concatenate the inflated contents of every `/Type /ObjStm` in `bytes`.
///
/// Deliberately not a PDF parser: it finds object-stream dictionaries, takes the
/// `stream`…`endstream` payload that follows each, and inflates it. That is
/// enough for the page count, and for a page box where the page tree cannot be
/// followed ([`page_box`]).
///
/// Only `/FlateDecode` streams are attempted (the only filter pdflatex, Ghost-
/// script, Cairo or matplotlib use for object streams), and only the first
/// [`MAX_OBJSTM_SCAN`] of them, so a pathological file cannot turn a size probe
/// into an unbounded decompression.
fn inflate_object_streams(bytes: &[u8]) -> Option<Vec<u8>> {
  /// Enough for any real document; a figure PDF has one or two.
  const MAX_OBJSTM_SCAN: usize = 64;
  /// Per-stream inflate ceiling, so a zip bomb cannot be handed to us as a
  /// figure. A page dictionary is a few hundred bytes.
  const MAX_INFLATED: u64 = 8 << 20;

  let mut out = Vec::new();
  let mut from = 0;
  let mut seen = 0;
  while seen < MAX_OBJSTM_SCAN {
    let Some(hit) = byte_find(&bytes[from..], b"/ObjStm") else {
      break;
    };
    let at = from + hit;
    from = at + b"/ObjStm".len();
    seen += 1;
    // The dictionary ends at `stream`, optionally followed by CR, then LF.
    let Some(rel) = byte_find(&bytes[at..], b"stream") else {
      continue;
    };
    // The stream's dictionary runs from its object header (`N G obj`) to `stream`, its keys in any order: an
    // Illustrator PDF writes `/Filter /FlateDecode` before `/Type /ObjStm` (1904.12947's Whitehead.pdf, whose page
    // box, page count and natural size were unreadable).
    let window = at.saturating_sub(1024);
    let dict_start = memchr::memmem::rfind(&bytes[window..at], b"obj").map_or(at, |p| window + p);
    let dict = &bytes[dict_start..at + rel];
    if byte_find(dict, b"/FlateDecode").is_none() {
      continue;
    }
    let mut start = at + rel + b"stream".len();
    if bytes.get(start) == Some(&b'\r') {
      start += 1;
    }
    if bytes.get(start) == Some(&b'\n') {
      start += 1;
    }
    let end = byte_find(&bytes[start..], b"endstream").map_or(bytes.len(), |e| start + e);
    let buf = inflate(&bytes[start..end], MAX_INFLATED);
    if buf.is_empty() {
      continue;
    }
    out.extend_from_slice(&buf);
    out.push(b'\n');
  }
  (!out.is_empty()).then_some(out)
}

/// Parse `TOKEN [ llx lly urx ury ]` from PDF content, returning `(w, h)`.
///
/// The PDF's bytes are searched as they are. The key, the brackets and the
/// numbers are ASCII, which a lossy UTF-8 copy keeps in the same order, so the
/// same box is found; the separators are PDF's own white space
/// ([`is_pdf_whitespace`]). Making that copy of a whole figure PDF cost, in
/// release instructions with `--preload=ar5iv.sty`, 18.7 % of arXiv
/// 2605.13583's conversion, 14.5 % of 2605.09543's and 8.0 % of 2605.08504's.
fn parse_pdf_box(content: &[u8], token: &[u8]) -> Option<[f64; 4]> {
  let start = byte_find(content, token)? + token.len();
  let rest = &content[start..];
  let lb = memchr::memchr(b'[', rest)?;
  let rb = memchr::memchr(b']', &rest[lb..])? + lb;
  let mut it = rest[lb + 1..rb]
    .split(|&b| is_pdf_whitespace(b))
    .filter(|s| !s.is_empty())
    .filter_map(|s| std::str::from_utf8(s).ok()?.parse::<f64>().ok());
  let [x0, y0, x1, y1] = [it.next()?, it.next()?, it.next()?, it.next()?];
  // A PDF rectangle may name any two opposite corners (ISO 32000-1 §7.9.5); read as lower left, upper right.
  Some([x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)])
}

/// Byte-level substring search.
fn byte_find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
  if needle.is_empty() || needle.len() > haystack.len() {
    return None;
  }
  memchr::memmem::find(haystack, needle)
}

/// Natural SVG size in pt, from the root `<svg>` element: the root
/// `width`/`height` lengths (a unitless value is CSS px, exactly as a browser
/// treats it), else the `viewBox` extent (user units ≈ CSS px) as a last
/// resort. Gives at least a correct aspect ratio, which is all a `width=`-ed
/// inclusion needs. `None` if the file isn't an SVG or has no usable geometry.
///
/// Width/height lead and the viewBox only backstops them — see
/// [`read_svg_viewport_px`] for the full rationale (issue #696).
fn read_svg_size_pt(path: &Path) -> Option<(f64, f64)> {
  let tag = &read_svg_root_tag(path)?;
  if let Some((w, h)) = svg_root_lengths_px(tag) {
    return Some((px_to_pt(w), px_to_pt(h)));
  }
  let (vw, vh) = svg_viewbox_extent(tag)?;
  // viewBox user units ≈ CSS px (1/96"); convert to pt for a plausible scale.
  Some((px_to_pt(vw), px_to_pt(vh)))
}

/// SVG **viewport** size in CSS px, the way a browser takes it: the root
/// `width`/`height` (a unitless value is CSS px), falling back to the `viewBox`
/// only when the lengths are absent or relative (`%`). `None` when neither is
/// usable, so the caller omits the dimensions and lets the browser size it.
///
/// Basis for `imagewidth`/`imageheight` in `LaTeXML::Post::Graphics`. The
/// `viewBox` is only a coordinate system, not the rendered size; preferring it
/// under-sized SVGs whose lengths disagreed with it (issue #696, reported by the
/// LaTeXML maintainer). Not parity-relevant: Perl parses no SVG — it renders via
/// Image::Magick, whose raster follows `width`/`height`, not the `viewBox`
/// (`Util/Image.pm:86-97`); `pdftocairo`/`mutool` are our own beyond-Perl
/// PDF→SVG pipeline, absent from Perl.
pub fn read_svg_viewport_px(path: &Path) -> Option<(u32, u32)> {
  let (w, h) = svg_tag_size_px(&read_svg_root_tag(path)?)?;
  Some((w.round().max(1.0) as u32, h.round().max(1.0) as u32))
}

/// [`read_svg_viewport_px`] of an SVG's text (its head suffices) already in memory, not rounded.
pub fn svg_size_px(head: &str) -> Option<(f64, f64)> { svg_tag_size_px(svg_root_tag(head)?) }

fn svg_tag_size_px(tag: &str) -> Option<(f64, f64)> {
  svg_root_lengths_px(tag).or_else(|| svg_viewbox_extent(tag))
}

/// `(width, height)` extent of the root `viewBox`, in user units (≈ CSS px).
/// Per the SVG grammar the four numbers are comma-**and/or**-whitespace
/// separated, so `viewBox="0,0,634,805"` must parse like `"0 0 634 805"`.
fn svg_viewbox_extent(tag: &str) -> Option<(f64, f64)> {
  let vb = svg_attr_value(tag, "viewBox")?;
  let mut it = vb
    .split(|c: char| c.is_whitespace() || c == ',')
    .filter(|s| !s.is_empty());
  let (_x, _y) = (it.next()?, it.next()?);
  let vw = it.next()?.parse::<f64>().ok()?;
  let vh = it.next()?.parse::<f64>().ok()?;
  Some((vw, vh))
}

/// An SVG length attribute in CSS px. A unitless value is user units, i.e. px.
/// `None` for anything that isn't an absolute length (`%`, `em`, `ex`, …) —
/// those are resolved against a viewport we don't have, so the caller must fall
/// back to the viewBox rather than treat the bare number as pixels.
pub fn svg_attr_len_px(tag: &str, name: &str) -> Option<f64> {
  svg_len_px(svg_attr_value(tag, name)?)
}

/// The root `<svg>` `width`/`height` as a CSS-px pair — the browser's sizing
/// basis. `Some` only when **both** are absolute lengths (a unitless value is
/// user units = px, a unit-bearing value is converted); `None` if either is
/// missing or relative (`%`, `em`, …), so the caller falls back to the viewBox.
fn svg_root_lengths_px(tag: &str) -> Option<(f64, f64)> {
  Some((
    svg_attr_len_px(tag, "width")?,
    svg_attr_len_px(tag, "height")?,
  ))
}

/// Parse an SVG/CSS length into CSS px (1/96"), or `None` if it carries no
/// absolute unit. Unitless = user units = px.
fn svg_len_px(raw: &str) -> Option<f64> {
  let raw = raw.trim();
  // Split the number from its unit — but `6.34e2` must not split at the
  // exponent's `e`, which would silently read 634 as 6.
  let mut split = raw.len();
  for (i, c) in raw.char_indices() {
    if (c.is_alphabetic() || c == '%') && !is_exponent(&raw[i..]) {
      split = i;
      break;
    }
  }
  let (num, unit) = raw.split_at(split);
  let v = num.trim().parse::<f64>().ok()?;
  match unit.trim() {
    "" | "px" => Some(v),
    "pt" => Some(v * 96.0 / 72.0),
    "in" => Some(v * 96.0),
    "cm" => Some(v * 96.0 / 2.54),
    "mm" => Some(v * 96.0 / 25.4),
    "pc" => Some(v * 16.0),
    "Q" => Some(v * 96.0 / 101.6),
    _ => None, // %, em, ex, rem, vw, … → no absolute length
  }
}

/// Does this trailing fragment start an exponent (`e-3`, `E+10`) rather than a
/// unit?
fn is_exponent(tail: &str) -> bool {
  let mut cs = tail.chars();
  matches!(cs.next(), Some('e') | Some('E'))
    && cs
      .next()
      .is_some_and(|c| c.is_ascii_digit() || c == '+' || c == '-')
}

/// CSS px (1/96") → TeX pt (1/72.27").
fn px_to_pt(px: f64) -> f64 { px * 72.27 / 96.0 }

#[cfg(test)]
mod candidate_order_tests {
  use super::*;

  /// Which orders of keys leave the image the size its options state, as pdflatex sizes `\includegraphics[…]` with
  /// adjustbox's `export` (row FIGADJUSTKEYS; 2010.12045).
  #[test]
  fn an_alignment_key_leaves_the_image_its_size() {
    for options in [
      "width=5cm,trim=1 1 1 1,clip=true",
      "width=5cm,valign=t,keepaspectratio=true",
      "valign=t,width=5cm",
      "raise=2pt,scale=.5",
      "width=5cm,left=",
      "width=5cm,right=5cm,valign=c",
    ] {
      assert!(graphicx_options_sized(options), "{options}");
    }
    for options in [
      "left=,width=5cm",
      // (TeX scales the raised box: its height is the strut's, or the image was sized before)
      "valign=t,height=3cm",
      "width=5cm,valign=t,totalheight=2cm",
      "width=5cm,valign=t,scale=.5",
      "valign=t,width=5cm,raise=2pt,scale=.5",
      "width=5cm,max width=3cm",
      // (graphbox's)
      "width=5cm,align=t",
    ] {
      assert!(!graphicx_options_sized(options), "{options}");
    }
  }

  /// The base-name retry's hits from one directory, listed by it in either order, come out in one: by type in
  /// `\Gin@extensions` order, its uppercase extensions after its lowercase ones (`x.jpg` before `x.PNG`, `x.pdf` before
  /// `x.PDF`, pdftex.def:597-600), then `.eps` (appended by epstopdf-base) and the other types, a type of no graphics
  /// rule last (0907.3747's `nuebar_limit.ps,nuebar_limit.pdf`).
  #[test]
  fn retry_hits_are_in_graphics_type_order_whatever_the_directory_order() {
    let expected = [
      "nuebar.pdf",
      "nuebar.jpg",
      "nuebar.PDF",
      "nuebar.PNG",
      "nuebar.eps",
      "nuebar.ps",
      "nuebar.EPS",
      "nuebar.xyz",
    ];
    for listed in [
      [
        "nuebar.ps",
        "nuebar.xyz",
        "nuebar.PDF",
        "nuebar.eps",
        "nuebar.pdf",
        "nuebar.PNG",
        "nuebar.jpg",
        "nuebar.EPS",
      ],
      [
        "nuebar.PNG",
        "nuebar.jpg",
        "nuebar.eps",
        "nuebar.pdf",
        "nuebar.xyz",
        "nuebar.PDF",
        "nuebar.EPS",
        "nuebar.ps",
      ],
    ] {
      let mut candidates: Vec<String> = listed.iter().map(|c| c.to_string()).collect();
      in_graphics_type_order(&mut candidates);
      assert_eq!(candidates, expected);
    }
  }

  /// An extensionless name's candidates come out in one order whatever order each directory lists its entries in:
  /// the same entries of `a/` and `b/` (searched in that order), fed as listed, reversed and rotated within each
  /// directory, give one set of lists, each by type, then search directory (det354 4b, review rev78w finding 1: the
  /// conversion guard `includegraphics_extensionless_candidates_in_type_order` passes on an ext4 `/tmp` without the
  /// sort; witness 2011.14197's `fig3.eps,fig3.pdf`).
  #[test]
  fn extensionless_candidates_in_one_order_whatever_the_directory_lists() {
    let directory = |dir: &str, names: &[&str]| -> Vec<(String, String)> {
      names
        .iter()
        .map(|n| (n.to_string(), format!("{dir}/{n}")))
        .collect()
    };
    let a = [
      "fig.eps",
      "fig",
      "notes.txt",
      "fig.PDF",
      "fig.pdf",
      "Fig.png",
      "fig.ps",
      "FIG",
      "fig.old.pdf",
    ];
    let b = ["fig.png", "fig.eps", "fig", "fig.pdf"];
    let reversed =
      |names: &[&'static str]| -> Vec<&'static str> { names.iter().rev().copied().collect() };
    let rotated = |names: &[&'static str], by: usize| -> Vec<&'static str> {
      let mut names = names.to_vec();
      let by = by % names.len();
      names.rotate_left(by);
      names
    };
    let expected = ImageCandidateLists {
      exact_names:        vec!["a/fig".to_string(), "b/fig".to_string()],
      extended_names:     [
        "a/fig.pdf",
        "b/fig.pdf",
        "b/fig.png",
        "a/fig.PDF",
        "a/fig.eps",
        "b/fig.eps",
        "a/fig.ps",
      ]
      .map(String::from)
      .to_vec(),
      nocase_exact_names: vec!["a/FIG".to_string()],
      nocase_candidates:  vec!["a/Fig.png".to_string()],
    };
    let listings: Vec<(Vec<&str>, Vec<&str>)> = vec![
      (a.to_vec(), b.to_vec()),
      (reversed(&a), reversed(&b)),
      (rotated(&a, 3), rotated(&b, 1)),
      (rotated(&a, 7), rotated(&b, 2)),
    ];
    for (listed_a, listed_b) in listings {
      let found = directory("a", &listed_a)
        .into_iter()
        .chain(directory("b", &listed_b));
      assert_eq!(
        image_candidate_lists(found, "fig"),
        expected,
        "a/ listed {listed_a:?}, b/ listed {listed_b:?}"
      );
    }
  }

  /// Hits of one type in several search directories keep the directories' search order (the order the search
  /// listed them), not their names' (`\graphicspath{{new/}{figs/}}`: `new/plot.pdf` first, as pdftex reads it; review
  /// rev78v2 finding 2); a better type in a later directory still comes first.
  #[test]
  fn retry_hits_of_one_type_keep_the_search_directory_order() {
    for (listed, expected) in [
      (["new/plot.eps", "new/plot.pdf", "figs/plot.pdf"], [
        "new/plot.pdf",
        "figs/plot.pdf",
        "new/plot.eps",
      ]),
      (["figs/plot.pdf", "new/plot.eps", "new/plot.pdf"], [
        "figs/plot.pdf",
        "new/plot.pdf",
        "new/plot.eps",
      ]),
      (["b/nuebar.ps", "a/nuebar.eps", "b/nuebar.eps"], [
        "b/nuebar.eps",
        "a/nuebar.eps",
        "b/nuebar.ps",
      ]),
    ] {
      let mut candidates: Vec<String> = listed.iter().map(|c| c.to_string()).collect();
      in_graphics_type_order(&mut candidates);
      assert_eq!(candidates, expected);
    }
  }
}

#[cfg(test)]
mod svg_geometry_tests {
  use super::*;

  /// Write `content` to a uniquely-named temp `.svg` and hand back the path.
  fn svg_file(name: &str, content: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("lximg-{}-{name}.svg", std::process::id()));
    std::fs::write(&path, content).expect("write svg fixture");
    path
  }

  #[test]
  fn root_tag_skips_the_prolog_and_stops_at_the_real_tag_end() {
    let head = "<?xml version=\"1.0\"?>\n<!-- a > in a comment -->\n<svg width=\"3\">\n<rect/>";
    assert_eq!(svg_root_tag(head), Some("<svg width=\"3\""));
    // A `>` inside an attribute value must not end the start tag.
    let quoted = r#"<svg desc="a > b" width="3"><rect/>"#;
    assert_eq!(svg_root_tag(quoted), Some(r#"<svg desc="a > b" width="3""#));
    assert_eq!(svg_root_tag("no svg here"), None);
  }

  /// A bare substring search reads `stroke-width` as `width`. Both attribute
  /// orders, since the bug only bites when the decoy comes first.
  #[test]
  fn attr_value_matches_whole_names_not_substrings() {
    let decoy_first = r#"<svg stroke-width="2" width="634" height="805""#;
    assert_eq!(svg_attr_value(decoy_first, "width"), Some("634"));
    assert_eq!(svg_attr_value(decoy_first, "stroke-width"), Some("2"));
    let decoy_last = r#"<svg width="634" stroke-width="2""#;
    assert_eq!(svg_attr_value(decoy_last, "width"), Some("634"));
    // A name that appears only as a suffix of another attribute is absent.
    assert_eq!(svg_attr_value(r#"<svg stroke-width="2""#, "width"), None);
  }

  #[test]
  fn attr_value_reads_both_quote_styles() {
    let single = r#"<svg xmlns='http://www.w3.org/2000/svg' width='634' height='805'"#;
    assert_eq!(svg_attr_value(single, "width"), Some("634"));
    assert_eq!(svg_attr_value(single, "height"), Some("805"));
    // Spaces around `=` are legal XML.
    assert_eq!(
      svg_attr_value(r#"<svg width = "634""#, "width"),
      Some("634")
    );
  }

  /// The unit table, in CSS px (1in = 96px). Every absolute unit SVG allows,
  /// plus the three shapes that must NOT be read as a pixel count.
  #[test]
  fn len_px_converts_absolute_units_and_rejects_relative_ones() {
    let cases: &[(&str, Option<f64>)] = &[
      ("634", Some(634.0)), // unitless = user units = px
      ("634px", Some(634.0)),
      ("10cm", Some(377.952_755_905_511_8)),
      ("7.5cm", Some(283.464_566_929_133_84)),
      ("100mm", Some(377.952_755_905_511_8)),
      ("4in", Some(384.0)),
      ("72pt", Some(96.0)),
      ("6pc", Some(96.0)),
      ("6.34e2", Some(634.0)), // exponent, not a `e` unit
      ("-5", Some(-5.0)),
      ("100%", None), // resolved against a viewport we don't have
      ("2em", None),
      ("50vw", None),
      ("", None),
      ("wide", None),
    ];
    for (raw, want) in cases {
      match (svg_len_px(raw), want) {
        (Some(got), Some(w)) => assert!(
          (got - w).abs() < 1e-9,
          "svg_len_px({raw:?}) = {got}, want {w}"
        ),
        (got, want) => assert_eq!(
          got.is_none(),
          want.is_none(),
          "svg_len_px({raw:?}) = {got:?}"
        ),
      }
    }
  }

  /// The viewport reader sizes the way a browser does: the root `width`/`height`
  /// lead, the `viewBox` only backstops them (issue #696). `pdftocairo -svg`
  /// writes `width="612pt"`, which a browser renders at 612·96/72 = 816 px — not
  /// the viewBox's 612. `mutool draw -F svg` writes a unitless `612`, i.e. 612
  /// px, matching its viewBox. Root tags copied verbatim from the tools.
  #[test]
  fn viewport_px_sizes_from_root_lengths_like_a_browser() {
    let pdftocairo = svg_file(
      "pdftocairo",
      r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="612pt" height="792pt" viewBox="0 0 612 792">
<defs/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&pdftocairo), Some((816, 1056)));
    let mutool = svg_file(
      "mutool",
      r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" version="1.1" width="612" height="792" viewBox="0 0 612 792">
<defs/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&mutool), Some((612, 792)));
    let _ = std::fs::remove_file(pdftocairo);
    let _ = std::fs::remove_file(mutool);
  }

  /// The `viewBox` is only a fallback now: it sizes the viewport iff the root
  /// carries no absolute `width`/`height`. When both are present the lengths win
  /// (that is the whole of issue #696), so a viewBox that disagrees with them is
  /// ignored for sizing.
  #[test]
  fn viewport_px_uses_the_viewbox_only_when_lengths_are_absent() {
    let vb_only = svg_file(
      "vb_only",
      r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 480"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&vb_only), Some((640, 480)));
    // Lengths present and disagreeing with the viewBox → lengths win.
    let both = svg_file(
      "vb_both",
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100" viewBox="0 0 640 480"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&both), Some((200, 100)));
    // A percentage width is not absolute → fall through to the viewBox.
    let pct_w = svg_file(
      "vb_pct",
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%" viewBox="0 0 640 480"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&pct_w), Some((640, 480)));
    for p in [vb_only, both, pct_w] {
      let _ = std::fs::remove_file(p);
    }
  }

  /// Without a viewBox the root lengths are the viewport — and they must be
  /// *converted*, not truncated. Reading `10cm` as 10 px is how a poster-sized
  /// drawing became a 10-pixel thumbnail (issue 498 follow-up).
  #[test]
  fn viewport_px_converts_unit_bearing_lengths_when_there_is_no_viewbox() {
    let cm = svg_file(
      "cm",
      r#"<svg xmlns="http://www.w3.org/2000/svg" width="10cm" height="7.5cm"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&cm), Some((378, 283)));
    let inch = svg_file("in", r#"<svg width="4in" height="2in"><rect/></svg>"#);
    assert_eq!(read_svg_viewport_px(&inch), Some((384, 192)));
    let quoted = svg_file(
      "sq",
      r#"<svg xmlns='http://www.w3.org/2000/svg' width='634' height='805'><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&quoted), Some((634, 805)));
    let decoy = svg_file(
      "decoy",
      r#"<svg xmlns="http://www.w3.org/2000/svg" stroke-width="2" width="634" height="805"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&decoy), Some((634, 805)));
    for p in [cm, inch, quoted, decoy] {
      let _ = std::fs::remove_file(p);
    }
  }

  /// A percentage-sized root with no viewBox has no intrinsic pixel size at
  /// all. `None` is the whole point: the caller then emits no width/height and
  /// the browser sizes the image itself, which is strictly better than
  /// asserting `width="100"`.
  #[test]
  fn viewport_px_declines_relative_lengths_rather_than_inventing_pixels() {
    let pct = svg_file("pct", r#"<svg width="100%" height="100%"><rect/></svg>"#);
    assert_eq!(read_svg_viewport_px(&pct), None);
    let none = svg_file(
      "bare",
      r#"<svg xmlns="http://www.w3.org/2000/svg"><rect/></svg>"#,
    );
    assert_eq!(read_svg_viewport_px(&none), None);
    for p in [pct, none] {
      let _ = std::fs::remove_file(p);
    }
  }

  /// The SVG grammar allows comma-separated viewBox numbers.
  #[test]
  fn viewport_px_parses_a_comma_separated_viewbox() {
    let comma = svg_file("comma", r#"<svg viewBox="0,0,634,805"><rect/></svg>"#);
    assert_eq!(read_svg_viewport_px(&comma), Some((634, 805)));
    let _ = std::fs::remove_file(comma);
  }

  /// `read_svg_size_pt` shares the viewport reader's precedence — root lengths
  /// first, viewBox second — differing only in that it answers "how big would
  /// this typeset (pt)?" rather than "how many px is the viewport?". SVG `pt` is
  /// a PostScript big point (1/72"), and a unitless length is CSS px.
  #[test]
  fn size_pt_prefers_absolute_lengths_then_falls_back_to_the_viewbox() {
    // 4in = 288.something TeX pt (72.27/in).
    let inch = svg_file(
      "pt_in",
      r#"<svg width="4in" height="2in" viewBox="0 0 10 5"><rect/></svg>"#,
    );
    let (w, h) = read_svg_size_pt(&inch).expect("absolute lengths");
    assert!((w - 4.0 * 72.27).abs() < 1e-9, "w = {w}");
    assert!((h - 2.0 * 72.27).abs() < 1e-9, "h = {h}");
    // SVG `pt` is a PostScript big point (1/72"), NOT a TeX pt (1/72.27") — so
    // `72pt` is one inch, i.e. 72.27 TeX pt. The old reader equated the two
    // units and under-reported every pt-sized SVG by 0.375%.
    let bigpt = svg_file("pt_pt", r#"<svg width="72pt" height="36pt"><rect/></svg>"#);
    let (w, h) = read_svg_size_pt(&bigpt).expect("pt lengths");
    assert!((w - 72.27).abs() < 1e-9, "w = {w}");
    assert!((h - 72.27 / 2.0).abs() < 1e-9, "h = {h}");
    let _ = std::fs::remove_file(bigpt);
    // Unitless lengths are CSS px, and they WIN over a disagreeing viewBox
    // (issue #696): 96 px → 72.27 pt, 48 px → 36.135 pt, not the viewBox's 634.
    let unitless = svg_file(
      "pt_len",
      r#"<svg width="96" height="48" viewBox="0 0 634 805"><rect/></svg>"#,
    );
    let (w, h) = read_svg_size_pt(&unitless).expect("root lengths");
    assert!((w - 72.27).abs() < 1e-9, "w = {w}");
    assert!((h - 72.27 / 2.0).abs() < 1e-9, "h = {h}");
    // Only a root without absolute lengths falls back to the viewBox.
    let vb_only = svg_file("pt_vb", r#"<svg viewBox="0 0 96 48"><rect/></svg>"#);
    let (w, h) = read_svg_size_pt(&vb_only).expect("viewBox fallback");
    assert!((w - 72.27).abs() < 1e-9, "w = {w}");
    assert!((h - 72.27 / 2.0).abs() < 1e-9, "h = {h}");
    for p in [inch, unitless, vb_only] {
      let _ = std::fs::remove_file(p);
    }
  }
}

/// Characterization tests for the engine-side image sizing pipeline.
///
/// **These pin behaviour, not correctness.** Several of the numbers below are
/// known to disagree with pdflatex — a PNG is assumed to be 100 dpi (Perl's
/// rule, DIVERGENCES #337), an SVG 96 dpi, and a raster box is quantized to whole
/// device pixels. An EPS BoundingBox was read as pixels too until 78z; it is bp
/// now, as TeX reads it (DIVERGENCES #886). They are recorded exactly as they are today so that the
/// planned unification of the sizing pipeline (one probe, one resolution
/// policy, one graphicx algebra) has to declare every change it makes instead
/// of drifting silently. When a value here changes, that is a decision, and the
/// comment above it says which way the current number leans.
///
/// Measured references, same 200x100 figure in each format, `\the\wd0` with no
/// graphicx options, recorded 2026-08-04:
///
/// | source              | pdflatex   | Perl LaTeXML | here       |
/// |---------------------|------------|--------------|------------|
/// | PNG 200x100 px      | 200.7495pt | 144.54pt     | 144.54pt   |
/// | EPS BBox 200x100 bp | 200.7495pt | (no sizer)   | 200.75pt   |
/// | PDF 200x100 bp      | 200.7495pt | (no sizer)   | 200.75pt   |
/// | SVG viewBox 200x100 | -          | (no sizer)   | 150.5625pt |
#[cfg(test)]
mod sizing_characterization_tests {
  use super::*;

  /// A fixture file in the temp directory, removed when dropped: each one used to stay behind, thousands of
  /// `lxsize-*` files per run of the suite.
  struct Fixture(PathBuf);

  impl std::ops::Deref for Fixture {
    type Target = Path;

    fn deref(&self) -> &Path { &self.0 }
  }

  impl Drop for Fixture {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
  }

  fn fixture(name: &str, bytes: &[u8]) -> Fixture {
    // A per-call sequence makes every fixture path unique. Two tests reused the
    // same `name` ("m.pdf"), so keying only on pid+name let them race on one temp
    // file when run in parallel: whichever wrote last won, and the other test's
    // reader saw the wrong bytes -> a flaky `None` under full-suite load (it only
    // surfaced when scheduling made the two writes overlap).
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("lxsize-{}-{seq}-{name}", std::process::id()));
    std::fs::write(&path, bytes).expect("write fixture");
    Fixture(path)
  }

  fn io_err(kind: std::io::ErrorKind) -> std::io::Error { std::io::Error::from(kind) }

  /// A genuine `NotFound` is a missing file, not a lock: it must map straight to
  /// `None` on the first attempt, with no retry and no sleep. The "no sleep"
  /// half is what keeps `read_pdf_page_box`/`read_image_dimensions` cheap for
  /// the common missing-figure case, so the perf argument depends on it.
  #[test]
  fn transient_retry_notfound_is_immediate_none() {
    let mut calls = 0u32;
    let got: Option<()> = with_transient_retry(|| {
      calls += 1;
      Err(io_err(std::io::ErrorKind::NotFound))
    });
    assert!(got.is_none(), "NotFound must map to None");
    assert_eq!(calls, 1, "NotFound must not be retried");
  }

  /// A lock that clears after a couple of tries: the op is retried and its
  /// eventual `Ok` is returned — a fresh figure is not silently dropped to 0x0.
  #[test]
  fn transient_retry_recovers_after_transient_errors() {
    let mut calls = 0u32;
    let got = with_transient_retry(|| {
      calls += 1;
      if calls < 3 {
        Err(io_err(std::io::ErrorKind::PermissionDenied))
      } else {
        Ok(42u32)
      }
    });
    assert_eq!(
      got,
      Some(42),
      "a clearing lock should be retried then succeed"
    );
    assert_eq!(calls, 3, "should retry until the op succeeds");
  }

  /// A persistent non-`NotFound` error gives up with `None` after the retry cap
  /// (1 initial attempt + 10 retries = 11 invocations) instead of looping.
  #[test]
  fn transient_retry_gives_up_after_cap() {
    let mut calls = 0u32;
    let got: Option<()> = with_transient_retry(|| {
      calls += 1;
      Err(io_err(std::io::ErrorKind::PermissionDenied))
    });
    assert!(got.is_none(), "a persistent error must give up with None");
    assert_eq!(calls, 11, "one attempt then retries up to the cap");
  }

  /// A minimal `%PDF-1.5` whose only object is a Flate-compressed object stream
  /// carrying `payload` — the shape pdflatex emits for a page tree since 1.5.
  fn objstm_pdf(payload: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(payload).expect("deflate");
    let body = enc.finish().expect("finish");
    let mut pdf = Vec::from(
      &b"%PDF-1.5\n1 0 obj\n<< /Type /ObjStm /N 1 /First 4 /Filter /FlateDecode >>\nstream\n"[..],
    );
    pdf.extend_from_slice(&body);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");
    pdf
  }

  /// A PNG header with the given IHDR dimensions. `read_image_dimensions` reads
  /// a fixed 32-byte prefix and takes bytes 16..24 as width/height, so an
  /// honest signature + IHDR is the whole contract; no CRC is consulted.
  fn png_header(w: u32, h: u32) -> Vec<u8> {
    let mut v = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    v.extend_from_slice(&13u32.to_be_bytes());
    v.extend_from_slice(b"IHDR");
    v.extend_from_slice(&w.to_be_bytes());
    v.extend_from_slice(&h.to_be_bytes());
    v.extend_from_slice(&[0x08, 0x02, 0x00, 0x00, 0x00]);
    v.extend_from_slice(&[0u8; 16]); // pad past the 32-byte read_exact
    v
  }

  /// A JPEG with a single SOF0 frame header. The reader scans markers for
  /// 0xC0..=0xCF (minus DHT/JPG/DAC) and takes height then width, big-endian.
  fn jpeg_header(w: u16, h: u16) -> Vec<u8> {
    let mut v = vec![0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x11, 0x08];
    v.extend_from_slice(&h.to_be_bytes());
    v.extend_from_slice(&w.to_be_bytes());
    v.extend_from_slice(&[0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01]);
    v.extend_from_slice(&[0xFF, 0xD9]);
    v.extend_from_slice(&[0u8; 16]);
    v
  }

  // ── layer 1: what each format probe returns, and in which unit ────────

  /// The DSC comments are read as bytes, in CR/LF lines, in a head window and,
  /// for `(atend)`, a tail window; a DOS EPS header is followed to its
  /// PostScript section. Each shape lost its box before (strict UTF-8 over the
  /// whole window, `str::lines`, no tail, no seek past the first 32 KB).
  #[test]
  fn postscript_boxes_are_read_as_bytes() {
    let bbox = Some((0.0, 0.0, 144.0, 72.0));
    let latin1 = fixture(
      "latin1.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%Title: caf\xe9\n%%BoundingBox: 0 0 144 72\n%%EndComments\n",
    );
    assert_eq!(
      read_postscript_boxes(&latin1).unwrap().bounding_box,
      bbox,
      "Latin-1 title"
    );
    assert_eq!(
      read_image_dimensions(&latin1),
      Some((144, 72)),
      "Latin-1 title"
    );

    let cr = fixture(
      "cr.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\r%%BoundingBox: 0 0 144 72\r%%EndComments\r",
    );
    assert_eq!(read_image_dimensions(&cr), Some((144, 72)), "CR line ends");

    // The trailer lies past the head window; an embedded document's box before
    // it does not count (the trailer's, the last, wins).
    let mut atend = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: (atend)\n%%EndComments\n".to_vec();
    atend
      .extend_from_slice(b"%%BeginDocument: inner.eps\n%%BoundingBox: 0 0 10 10\n%%EndDocument\n");
    atend.extend(std::iter::repeat_n(b"% filler\n".as_slice(), 5000).flatten());
    atend.extend_from_slice(b"%%Trailer\n%%BoundingBox: 0 0 144 72\n%%EOF\n");
    let atend = fixture("atend.eps", &atend);
    assert_eq!(
      read_postscript_boxes(&atend).unwrap().bounding_box,
      bbox,
      "(atend) trailer"
    );

    // Within one window: the trailer's box is the last at the top level; the
    // embedded document's own trailer, earlier in the tail, does not count.
    let two_trailers = fixture(
      "two_trailers.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: (atend)\n%%EndComments\n\
        %%BeginDocument: inner.eps\n%%BoundingBox: (atend)\n%%Trailer\n%%BoundingBox: 0 0 10 10\n\
        %%EndDocument\n%%Trailer\n%%BoundingBox: 0 0 144 72\n%%EOF\n",
    );
    assert_eq!(
      read_postscript_boxes(&two_trailers).unwrap().bounding_box,
      bbox,
      "outer trailer"
    );

    // The first box decides: an embedded document's `(atend)` or HiRes box is its
    // own (graphics.sty `\Gread@eps`, epstopdf keep the first real box).
    let embedded = fixture(
      "embedded.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 144 72\n%%EndComments\n\
        %%BeginDocument: inner.eps\n%%BoundingBox: (atend)\n%%HiResBoundingBox: 0 0 10 10\n\
        %%Trailer\n%%BoundingBox: 0 0 10 10\n%%EndDocument\n",
    );
    let bad_first = fixture(
      "bad_first.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: none\n%%BoundingBox: 0 0 144 72\n",
    );
    assert_eq!(
      read_postscript_boxes(&bad_first).unwrap().bounding_box,
      bbox,
      "unreadable first"
    );
    let boxes = read_postscript_boxes(&embedded).unwrap();
    assert_eq!(
      (boxes.bounding_box, boxes.hires_bounding_box),
      (bbox, None),
      "embedded"
    );
    assert_eq!(
      read_image_dimensions(&embedded),
      Some((144, 72)),
      "embedded"
    );

    // A DOS EPS whose preview comes first, putting the PostScript past 32 KB.
    let ps = b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 144 72\n%%EndComments\n";
    let preview = vec![0xFFu8; 40_000];
    let ps_offset = 30 + preview.len() as u32;
    let mut dos = b"\xc5\xd0\xd3\xc6".to_vec();
    for field in [ps_offset, ps.len() as u32, 0, 0, 30, preview.len() as u32] {
      dos.extend_from_slice(&field.to_le_bytes());
    }
    dos.extend_from_slice(&[0xFF, 0xFF]);
    dos.extend_from_slice(&preview);
    dos.extend_from_slice(ps);
    let dos = fixture("dos.eps", &dos);
    assert_eq!(
      read_image_dimensions(&dos),
      Some((144, 72)),
      "DOS EPS header"
    );
  }

  /// The JPEG reader seeks from segment to segment to the frame header, past
  /// application segments and fill bytes, and never reads the scan data.
  #[test]
  fn jpeg_frame_size_skips_segments() {
    let mut jpg = vec![0xFF, 0xD8];
    // APP1 of 60,000 bytes (an Exif thumbnail), then a fill byte before SOF2.
    jpg.extend_from_slice(&[0xFF, 0xE1]);
    jpg.extend_from_slice(&60_000u16.to_be_bytes());
    jpg.extend(std::iter::repeat_n(0u8, 60_000 - 2));
    jpg.extend_from_slice(&[0xFF, 0xFF, 0xC2, 0x00, 0x11, 0x08]);
    jpg.extend_from_slice(&480u16.to_be_bytes());
    jpg.extend_from_slice(&640u16.to_be_bytes());
    jpg.extend_from_slice(&[
      0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01, 0xFF, 0xD9,
    ]);
    assert_eq!(
      read_image_dimensions(&fixture("app1.jpg", &jpg)),
      Some((640, 480))
    );
    // Scan data before any frame: no size.
    let no_frame = [0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x12, 0x34, 0xFF, 0xD9];
    let mut no_frame = no_frame.to_vec();
    no_frame.extend_from_slice(&[0u8; 32]);
    assert_eq!(
      read_image_dimensions(&fixture("noframe.jpg", &no_frame)),
      None
    );
  }

  /// PNG and JPEG report true device pixels; EPS reports **bp** through the
  /// same `(u32, u32)` channel. `read_image_size` tells them apart
  /// (`ImageSize::Pixels` / `ImageSize::PostScriptBp`, 78z), which is what the
  /// digestion-time sizer reads; this projection is pinned so its callers'
  /// numbers stay visible.
  #[test]
  fn read_image_dimensions_returns_pixels_for_raster_and_bp_for_eps() {
    let png = fixture("dims.png", &png_header(200, 100));
    assert_eq!(read_image_dimensions(&png), Some((200, 100)), "PNG IHDR px");

    let jpg = fixture("dims.jpg", &jpeg_header(640, 480));
    assert_eq!(read_image_dimensions(&jpg), Some((640, 480)), "JPEG SOF px");

    // 200 x 100 **bp**, handed back as if it were 200 x 100 pixels.
    let eps = fixture(
      "dims.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\n%%EndComments\n",
    );
    assert_eq!(
      read_image_dimensions(&eps),
      Some((200, 100)),
      "EPS bp-as-px"
    );

    // The BoundingBox decides when both are present, as graphics.sty's `\Gread@eps` and epstopdf read it (latex and
    // pdflatex 200.75pt x 100.375pt); until 78z the HiResBoundingBox won, rounded, (200, 99).
    let hires = fixture(
      "hires.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\n\
        %%HiResBoundingBox: 0 0 199.5 99.4\n%%EndComments\n",
    );
    assert_eq!(
      read_image_dimensions(&hires),
      Some((200, 100)),
      "the BoundingBox wins"
    );
    assert_eq!(
      read_image_size(&hires),
      Some(ImageSize::PostScriptBp(200.0, 100.0))
    );
    // Only without a BoundingBox does the HiResBoundingBox size the file, unrounded.
    let hires_only = fixture(
      "hires_only.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%HiResBoundingBox: 0 0 199.5 99.4\n%%EndComments\n",
    );
    assert_eq!(
      read_image_size(&hires_only),
      Some(ImageSize::PostScriptBp(199.5, 99.4))
    );

    // Formats this reader does not know stay `None` — that is what routes a
    // PDF or an SVG to the `natural_size_pt` fallback.
    let pdf = fixture(
      "dims1.pdf",
      b"%PDF-1.4\n1 0 obj\n<< /MediaBox [0 0 200 100] >>\nendobj\n",
    );
    assert_eq!(
      read_image_dimensions(&pdf),
      None,
      "PDF is not this reader's job"
    );
  }

  /// The PDF page box: CropBox is pdfTeX's default and wins over MediaBox, and
  /// a box compressed into an object stream is inflated and read.
  ///
  /// That last case is not hypothetical. Across 14 real PDFs in this repo, 5
  /// returned `None` before the object-stream pass, correlating exactly with
  /// `ObjStm` — the default for `%PDF-1.5` and later, which is what modern
  /// pdflatex emits — and those figures reached the engine with a 0x0 natural
  /// box. All 14 now match `pdfinfo` exactly.
  #[test]
  fn read_pdf_page_box_prefers_cropbox_and_reaches_into_object_streams() {
    let media = fixture("m.pdf", b"%PDF-1.4\n<< /MediaBox [0 0 200 100] >>\n");
    assert_eq!(read_pdf_page_box(&media, 1), Some((200.0, 100.0)));

    let both = fixture(
      "b.pdf",
      b"%PDF-1.4\n<< /MediaBox [0 0 612 792] /CropBox [0 0 200 100] >>\n",
    );
    assert_eq!(
      read_pdf_page_box(&both, 1),
      Some((200.0, 100.0)),
      "CropBox wins"
    );

    // Non-zero origin: the box is the extent, not the corner.
    let offset = fixture("o.pdf", b"%PDF-1.4\n<< /MediaBox [10 20 210 120] >>\n");
    assert_eq!(read_pdf_page_box(&offset, 1), Some((200.0, 100.0)));
    // Opposite corners in either order name the same rectangle: `\pdfximagebbox` reports lower left, upper right.
    let flipped = fixture("f.pdf", b"%PDF-1.4\n<< /MediaBox [210 120 10 20] >>\n");
    assert_eq!(
      read_pdf_page_box_corners(&flipped, 1),
      Some([10.0, 20.0, 210.0, 120.0])
    );

    // A real object stream: the box exists only as deflated bytes.
    let objstm = fixture(
      "h.pdf",
      &objstm_pdf(b"5 0 << /Type /Page /MediaBox [0 0 200 100] >>"),
    );
    assert_eq!(read_pdf_page_box(&objstm, 1), Some((200.0, 100.0)));

    // A CropBox inside the stream still wins over a MediaBox beside it.
    let cropped = fixture(
      "hc.pdf",
      &objstm_pdf(b"5 0 << /MediaBox [0 0 612 792] /CropBox [0 0 200 100] >>"),
    );
    assert_eq!(read_pdf_page_box(&cropped, 1), Some((200.0, 100.0)));

    // The stream dictionary's keys in another order (`/Filter` before `/Type`, as Illustrator writes them).
    let filter_first = {
      use std::io::Write;
      let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
      enc
        .write_all(b"13 0 <</CropBox[0.0 0.0 108.056 52.537]/Type/Page>>")
        .expect("deflate");
      let mut pdf = Vec::from(
        &b"%PDF-1.6\r82 0 obj\r<</Filter/FlateDecode/First 5/Length 60/N 1/Type/ObjStm>>stream\r\n"
          [..],
      );
      pdf.extend_from_slice(&enc.finish().expect("finish"));
      pdf.extend_from_slice(b"\r\nendstream\rendobj\r");
      fixture("hf.pdf", &pdf)
    };
    assert_eq!(
      read_pdf_page_box_corners(&filter_first, 1),
      Some([0.0, 0.0, 108.056, 52.537])
    );

    // Nothing readable anywhere: an object stream we cannot inflate.
    let opaque = fixture(
      "ho.pdf",
      b"%PDF-1.5\n<< /Type /ObjStm /N 12 /Filter /FlateDecode >>\nstream\nnot-zlib\nendstream\n",
    );
    assert_eq!(read_pdf_page_box(&opaque, 1), None);
  }

  /// The size and page-count probes search the PDF's bytes, which need not be
  /// UTF-8 (binary comment line, text strings in a dictionary). A byte that is
  /// not UTF-8 inside the `/Pages` dictionary, before its `/Count`: the count
  /// scan sliced a lossy UTF-8 copy of the file at every byte index and
  /// panicked inside the U+FFFD that byte had become.
  #[test]
  fn pdf_probes_read_through_non_utf8_bytes() {
    let pages = fixture(
      "p8.pdf",
      b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n<< /Type /Pages /Title (\xE9t\xE9) /Count 3 >>\n",
    );
    assert_eq!(read_pdf_page_count(&pages), Some(3));

    // The box's numbers may be separated by any PDF white space, here FF and HT.
    let boxed = fixture(
      "b8.pdf",
      b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n<< /Title (\xE9) /MediaBox [0\x0c0 200\t100] >>\n",
    );
    assert_eq!(read_pdf_page_box(&boxed, 1), Some((200.0, 100.0)));

    // The same through an object stream, and a token that is not UTF-8 in the box.
    let streamed = fixture(
      "s8.pdf",
      &objstm_pdf(b"2 0 << /Type /Pages /T (\xE9) /Count 4 >>"),
    );
    assert_eq!(read_pdf_page_count(&streamed), Some(4));
    let odd = fixture("o8.pdf", b"%PDF-1.4\n<< /MediaBox [0 0 \xFF 200 100] >>\n");
    assert_eq!(read_pdf_page_box(&odd, 1), Some((200.0, 100.0)));
    // NUL is PDF white space; a UTF-8 NBSP between digits is not.
    let nul = fixture("n8.pdf", b"%PDF-1.4\n<< /MediaBox [0\x000 200 100] >>\n");
    assert_eq!(read_pdf_page_box(&nul, 1), Some((200.0, 100.0)));
    let nbsp = fixture(
      "nb8.pdf",
      b"%PDF-1.4\n<< /MediaBox [0 0 200\xC2\xA0100 50] >>\n",
    );
    assert_eq!(read_pdf_page_box(&nbsp, 1), None);

    // No `/Pages` dictionary: the `/Type /Page` objects are counted, not `/Pages`.
    let loose = fixture(
      "l8.pdf",
      b"%PDF-1.4\n<< /Type /Page /T (\xFF) >>\n<< /Type/Page >>\n<< /Type /Pagesx >>\n",
    );
    assert_eq!(read_pdf_page_count(&loose), Some(2));
  }

  /// What `read` gives for a file `first`, for the file replaced by `second` in the same conversion, and for it in the
  /// next one, whose start clears the memos: a file changed in between shows a read, where a clock only hints at one.
  fn across_a_replacement<T>(
    name: &str,
    first: &[u8],
    second: &[u8],
    read: impl Fn(&Path) -> T,
  ) -> [T; 3] {
    clear_image_size_memo();
    let file = fixture(name, first);
    let before = read(&file);
    std::fs::write(&*file, second).expect("replace the fixture");
    let replaced = read(&file);
    clear_image_size_memo();
    [before, replaced, read(&file)]
  }

  /// `IMAGE_DIMENSIONS_MEMO`: an image's size is read once a conversion.
  #[test]
  fn an_image_size_is_read_once() {
    assert_eq!(
      across_a_replacement(
        "once.png",
        &png_header(200, 100),
        &png_header(30, 40),
        read_image_size
      ),
      [(200, 100), (200, 100), (30, 40)].map(|(w, h)| Some(ImageSize::Pixels(w, h)))
    );
  }

  /// `PDF_PAGE_BOX_MEMO`: a PDF page's box is read once a conversion, each page's for itself.
  #[test]
  fn a_pdf_page_box_is_read_once() {
    let two_pages = |first: &str, second: &str| {
      format!(
        "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {first}] >>\nendobj\n\
         4 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {second}] >>\nendobj\n\
         trailer\n<< /Root 1 0 R >>\n"
      )
    };
    let boxes = |path: &Path| [1, 2].map(|page| read_pdf_page_box(path, page));
    assert_eq!(
      across_a_replacement(
        "once.pdf",
        two_pages("200 100", "300 150").as_bytes(),
        two_pages("30 40", "50 60").as_bytes(),
        boxes
      ),
      [
        [Some((200.0, 100.0)), Some((300.0, 150.0))],
        [Some((200.0, 100.0)), Some((300.0, 150.0))],
        [Some((30.0, 40.0)), Some((50.0, 60.0))],
      ]
    );
  }

  /// `PDF_PAGE_COUNT_MEMO`: a PDF's page count is read once a conversion.
  #[test]
  fn a_pdf_page_count_is_read_once() {
    assert_eq!(
      across_a_replacement(
        "count.pdf",
        b"%PDF-1.4\n<< /Type /Pages /Count 3 >>\n",
        b"%PDF-1.4\n<< /Type /Pages /Count 7 >>\n",
        read_pdf_page_count
      ),
      [Some(3), Some(3), Some(7)]
    );
  }

  /// `natural_size_pt` is the only place a file-read number is actually
  /// converted from its own unit into TeX pt — and it uses a different
  /// resolution per format: PDF at 72 (bp), SVG at 96 (CSS px).
  #[test]
  fn natural_size_pt_uses_72_for_pdf_and_96_for_svg() {
    let pdf = fixture("n.pdf", b"%PDF-1.4\n<< /MediaBox [0 0 200 100] >>\n");
    let (w, h) = natural_size_pt(&pdf, 1).expect("pdf box");
    assert!((w - 200.0 * 72.27 / 72.0).abs() < 1e-9, "w = {w}"); // 200.75
    assert!((h - 100.0 * 72.27 / 72.0).abs() < 1e-9, "h = {h}");

    let svg = fixture("n.svg", br#"<svg viewBox="0 0 200 100"><rect/></svg>"#);
    let (w, h) = natural_size_pt(&svg, 1).expect("svg viewport");
    assert!((w - 200.0 * 72.27 / 96.0).abs() < 1e-9, "w = {w}"); // 150.5625
    assert!((h - 100.0 * 72.27 / 96.0).abs() < 1e-9, "h = {h}");

    // A raster file has no page box and no SVG root: `None`, so the caller
    // keeps whatever the pixel reader gave it.
    let png = fixture("n.png", &png_header(200, 100));
    assert_eq!(natural_size_pt(&png, 1), None);
  }

  /// The compiled op *sequence* depends on where `angle` sits relative to the
  /// sizing keys — the ordering graphicx and pdflatex both honour. Pinned at the
  /// parse layer so the rule is guarded without a rasterizer: `angle` before a
  /// sizing key rotates first, after it rotates last, and a rotation with no
  /// sizing key at all rotates first.
  #[test]
  fn parse_orders_rotation_by_key_position() {
    use GraphicxOp::*;
    let w100 = ScaleTo {
      w:           Some(to_bp("100pt")),
      h:           None,
      keep_aspect: true,
    };
    assert_eq!(
      parse_graphicx_options("angle=90,width=100pt"),
      vec![Rotate(90.0), w100.clone()],
      "angle first -> rotate then scale"
    );
    assert_eq!(
      parse_graphicx_options("width=100pt,angle=90"),
      vec![w100, Rotate(90.0)],
      "width first -> scale then rotate"
    );
    assert_eq!(
      parse_graphicx_options("angle=90"),
      vec![Rotate(90.0)],
      "no sizing key -> rotate first (trivially)"
    );
    // scale is a sizing key too, so it flips the order the same way.
    assert_eq!(
      parse_graphicx_options("angle=90,scale=2")[0],
      Rotate(90.0),
      "angle before scale -> rotate first"
    );
    assert_eq!(
      parse_graphicx_options("scale=2,angle=90")[1],
      Rotate(90.0),
      "angle after scale -> rotate last"
    );
  }

  // ── layer 3a: the pt-space algebra (fallback branch) ──────────────────

  /// `graphicx_box_pt` works in pt throughout and never quantizes, so an
  /// explicit `width=100pt` comes out as exactly 100pt. Compare
  /// `sizer_quantizes_the_box_to_whole_device_pixels` below, which is the
  /// px-space algebra answering the *same* request with 99.7326pt.
  #[test]
  fn graphicx_box_pt_table() {
    let pt = |d: Dimension| d.value_of() as f64 / 65536.0;
    let case = |opts: &str| {
      let (w, h) = graphicx_box_pt(200.0, 100.0, &parse_graphicx_options(opts));
      (pt(w), pt(h))
    };
    let near = |got: (f64, f64), want: (f64, f64), label: &str| {
      assert!(
        (got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3,
        "{label}: got {got:?}, want {want:?}"
      );
    };
    near(case(""), (200.0, 100.0), "no options = natural size");
    near(
      case("width=100pt"),
      (100.0, 50.0),
      "width= drives height by aspect",
    );
    near(
      case("height=25pt"),
      (50.0, 25.0),
      "height= drives width by aspect",
    );
    near(
      case("totalheight=25pt"),
      (50.0, 25.0),
      "totalheight aliases height",
    );
    near(case("scale=0.5"), (100.0, 50.0), "scale=");
    near(
      case("width=100pt,height=80pt"),
      (100.0, 80.0),
      "both, no keepaspect",
    );
    // keepaspectratio drops the more extreme request and fits inside the box.
    near(
      case("width=100pt,height=80pt,keepaspectratio"),
      (100.0, 50.0),
      "keepaspectratio fits width",
    );
    near(
      case("width=400pt,height=80pt,keepaspectratio"),
      (160.0, 80.0),
      "keepaspectratio fits height",
    );
    // An explicit width wins over scale (scale is only consulted when neither
    // width nor height is given).
    near(
      case("scale=2,width=100pt"),
      (100.0, 50.0),
      "width beats scale",
    );
    // Units other than pt parse through `Dimension::from_str`.
    near(case("width=1in"), (72.27, 36.135), "in parses");
    // A degenerate natural size carries no aspect ratio, and a lone `width=`
    // always wants one — Perl abandons the computation rather than guess
    // (`Util/Image.pm` L234), reporting nothing, i.e. a zero box.
    let (w, h) = graphicx_box_pt(0.0, 0.0, &parse_graphicx_options("width=100pt"));
    near((pt(w), pt(h)), (0.0, 0.0), "zero natural height");
  }

  // ── layer 3b: the px-space algebra, and the whole seam ────────────────

  /// Drive the real entry point, `image_graphicx_sizer`, with an absolute
  /// candidate path so no `SOURCEDIRECTORY` is needed. Returns cached
  /// (width, height) in pt.
  fn sizer_pt(path: &Path, options: &str) -> (f64, f64) {
    let mut w = Whatsit::default();
    w.set_property("candidates", path.to_string_lossy().to_string());
    w.set_property("options", options.to_string());
    image_graphicx_sizer(&mut w);
    let get = |k: &str| match w.get_property(k).map(|c| c.into_owned()) {
      Some(Stored::Dimension(d)) => d.value_of() as f64 / 65536.0,
      other => panic!("{k} was {other:?}"),
    };
    (get("cached_width"), get("cached_height"))
  }

  /// `page=N` sizes that page (1510.06998: 97 diagrams of one pictures file, each its own size), through a nested page
  /// tree; the file's only page, or one it lacks, is as before. The sizes are pdflatex's
  /// `\the\wd` and `\the\ht`; a page past the last is its Error.
  #[test]
  fn page_option_sizes_that_page() {
    let pdf = fixture(
      "pages.pdf",
      b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
        2 0 obj\n<< /Type /Pages /Kids [3 0 R 4 0 R 7 0 R] /Count 4 >>\nendobj\n\
        3 0 obj\n<< /Type /Page /MediaBox [0 0 100 50] >>\nendobj\n\
        4 0 obj\n<< /Type /Pages /MediaBox [0 0 40 30] /Kids [5 0 R 6 0 R] /Count 2 >>\nendobj\n\
        5 0 obj\n<< /Type /Page >>\nendobj\n6 0 obj\n<< /Type /Page /MediaBox [0 0 80 20] >>\nendobj\n\
        7 0 obj\n<< /Type /Page /MediaBox [0 0 60 60] >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n",
    );
    for (options, w, h) in [
      ("", 100.0, 50.0),
      ("page=1", 100.0, 50.0),
      ("draft=false,page=2", 40.0, 30.0),
      ("page=3", 80.0, 20.0),
      ("page=4", 60.0, 60.0),
      ("page=2,scale=2", 80.0, 60.0),
      ("page=2,page=4", 60.0, 60.0),
      ("page=5", 100.0, 50.0),
    ] {
      let (width, height) = sizer_pt(&pdf, options);
      assert!(
        (width - bp_to_pt(w)).abs() < 0.01 && (height - bp_to_pt(h)).abs() < 0.01,
        "{options}: {width} x {height}"
      );
    }
  }

  /// **The whole engine-side seam, as one matrix.** Same 200x100 figure in
  /// four containers, eight option strings, `cached_width`/`cached_height` in
  /// pt. This is the table the unified pipeline has to reproduce, row by row,
  /// or explicitly change.
  ///
  /// What each surprising row records:
  ///
  /// * **Three resolutions.** With no options the same figure is 200.75pt as a
  ///   PNG (72 dpi, pdfTeX's `\pdfimageresolution`, where it states none; at
  ///   100 dpi, 144.54pt, until OD #1188), a PDF or an EPS (bp; the EPS was read
  ///   as 100 dpi pixels until 78z), 150.5625pt as an SVG (96 dpi, CSS px), and
  ///   0 as a PDF whose page box sits in an object stream. pdflatex says
  ///   200.7495pt for the PNG, the EPS and the PDF alike. A PNG that states
  ///   300 dpi is its pixels at 300 dpi.
  /// * **One algebra**, `graphicx_box_pt`, in pt. Until OD #1188 a PNG took a
  ///   px-space branch that read graphicx's bp as pt and quantized the box to a
  ///   whole pixel: `width=100pt` was 99.7326pt (KNOWN_PERL_ERRORS #1142).
  /// * **A single dimension always preserves aspect**, on both branches, as
  ///   Perl does by compiling `width=` alone into a scale-to with a 999999
  ///   sentinel and `keep_aspect` forced on (`Util/Image.pm` L188-189). Until
  ///   2026-08-04 the px branch left the height at its natural value; the
  ///   `keepaspectratio=true` that `graphicx_sty` injects had been hiding it
  ///   from ordinary LaTeX.
  /// * **`angle=` rotates the reserved box** (Perl L238-242). Until 2026-08-04
  ///   neither branch implemented the op, so a sideways figure reserved its
  ///   unrotated width — a Rust-only gap, since Perl has always rotated:
  ///   measured `angle=90` on the PNG gives Perl 72.27 x 144.54, and that is
  ///   now what this matrix pins.
  /// * **The last-resort branch** (unreadable page box) honours an explicit
  ///   `width=`/`height=` and reports 0 for the dimension not asked for.
  #[test]
  fn sizer_matrix_across_formats_and_options() {
    let png = fixture("m.png", &png_header(200, 100));
    // 600x300 px at 300 dpi (11811 px/m): 2in x 1in.
    let mut png300 = png_header(600, 300)[..33].to_vec();
    png300.extend_from_slice(&9u32.to_be_bytes());
    png300.extend_from_slice(b"pHYs");
    png300.extend_from_slice(&[0, 0, 0x2e, 0x23, 0, 0, 0x2e, 0x23, 1, 0, 0, 0, 0]);
    let png300 = fixture("m300.png", &png300);
    let eps = fixture(
      "m.eps",
      b"%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 200 100\n",
    );
    let pdf = fixture("m.pdf", b"%PDF-1.4\n<< /MediaBox [0 0 200 100] >>\n");
    let svg = fixture("m.svg", br#"<svg viewBox="0 0 200 100"><rect/></svg>"#);
    let objstm = fixture("m2.pdf", b"%PDF-1.5\n<< /Type /ObjStm >>\nstream\n..\n");

    // (source, options, expected width pt, expected height pt)
    #[rustfmt::skip]
    let matrix: &[(&str, &str, f64, f64)] = &[
      // A raster: its pixels at 72 dpi when it states no resolution, else at its own.
      ("png", "",                                 200.7500, 100.3750),
      ("png", "width=100pt,keepaspectratio=true", 100.0000,  50.0000),
      ("png", "width=100pt",                      100.0000,  50.0000),
      ("png", "scale=0.5",                        100.3750,  50.1875),
      ("png", "height=25pt,keepaspectratio=true",  50.0000,  25.0000),
      ("png", "width=100pt,height=80pt",          100.0000,  80.0000),
      ("png", "width=1in,keepaspectratio=true",    72.2700,  36.1350),
      ("png", "angle=90",                         100.3750, 200.7500),
      ("png300", "",                              144.5400,  72.2700),
      ("png300", "scale=0.5",                      72.2700,  36.1350),
      // pt-space branch: the vector formats, no quantization — an EPS BoundingBox
      // in bp (78z; it was read as pixels, 144.54pt for the natural size).
      ("eps", "",                                 200.7500, 100.3750),
      ("eps", "width=100pt,keepaspectratio=true", 100.0000,  50.0000),
      ("eps", "width=100pt",                      100.0000,  50.0000),
      ("eps", "scale=0.5",                        100.3750,  50.1875),
      ("eps", "height=25pt,keepaspectratio=true",  50.0000,  25.0000),
      ("eps", "width=100pt,height=80pt",          100.0000,  80.0000),
      ("eps", "width=1in,keepaspectratio=true",    72.2700,  36.1350),
      ("eps", "angle=90",                         100.3750, 200.7500),
      ("pdf", "",                                 200.7500, 100.3750),
      ("pdf", "width=100pt,keepaspectratio=true", 100.0000,  50.0000),
      ("pdf", "width=100pt",                      100.0000,  50.0000),
      ("pdf", "scale=0.5",                        100.3750,  50.1875),
      ("pdf", "height=25pt,keepaspectratio=true",  50.0000,  25.0000),
      ("pdf", "width=100pt,height=80pt",          100.0000,  80.0000),
      ("pdf", "width=1in,keepaspectratio=true",    72.2700,  36.1350),
      ("pdf", "angle=90",                         100.3750, 200.7500),
      ("svg", "",                                 150.5625,  75.2812),
      ("svg", "width=100pt,keepaspectratio=true", 100.0000,  50.0000),
      ("svg", "width=100pt",                      100.0000,  50.0000),
      ("svg", "scale=0.5",                         75.2812,  37.6406),
      ("svg", "height=25pt,keepaspectratio=true",  50.0000,  25.0000),
      ("svg", "width=100pt,height=80pt",          100.0000,  80.0000),
      ("svg", "width=1in,keepaspectratio=true",    72.2700,  36.1350),
      ("svg", "angle=90",                          75.2812, 150.5625),
      // last resort: nothing measurable, only an explicit request is honoured.
      ("objstm", "",                                0.0000,   0.0000),
      ("objstm", "width=100pt,keepaspectratio=true", 100.0000, 0.0000),
      ("objstm", "width=100pt",                    100.0000,   0.0000),
      ("objstm", "scale=0.5",                        0.0000,   0.0000),
      ("objstm", "height=25pt,keepaspectratio=true", 0.0000,  25.0000),
      ("objstm", "width=100pt,height=80pt",        100.0000,  80.0000),
      ("objstm", "width=1in,keepaspectratio=true",  72.2700,   0.0000),
      ("objstm", "angle=90",                         0.0000,   0.0000),
    ];

    // Report EVERY divergence, not just the first: when this matrix moves it is
    // usually because a shared rule changed, and the whole delta is the useful
    // signal.
    let mut deltas = Vec::new();
    for (src, opts, want_w, want_h) in matrix {
      let path = match *src {
        "png" => &png,
        "png300" => &png300,
        "eps" => &eps,
        "pdf" => &pdf,
        "svg" => &svg,
        _ => &objstm,
      };
      let (w, h) = sizer_pt(path, opts);
      // 1e-3 pt is ~1/70000 inch: far tighter than any behaviour change, loose
      // enough to survive `Dimension`'s fixed-point round trip.
      if (w - want_w).abs() >= 1e-3 || (h - want_h).abs() >= 1e-3 {
        deltas.push(format!(
          "  {src:<7} [{opts}]\n      pinned ({want_w:.4}, {want_h:.4})  got ({w:.4}, {h:.4})"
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

  /// Perl `image_graphicx_complex`'s trim/clip arm (`Util/Image.pm` L400-418),
  /// on a 200×100 raster at 72 dpi (1 px = 1 bp): `trim=100 0 0 50` keeps the
  /// bottom-right quadrant and `viewport=0 0 100 50` the bottom-left one, as
  /// pdflatex shows them; a box over the whole image crops nothing.
  #[test]
  fn graphicx_crop_rect_follows_perl_trim_and_viewport() {
    let trim = GraphicxOp::Trim {
      l: 100.0,
      b: 0.0,
      r: 0.0,
      t: 50.0,
    };
    assert_eq!(
      graphicx_crop_rect(200, 100, &trim, 1.0),
      Some((100, 50, 100, 50))
    );
    let viewport = GraphicxOp::Clip {
      l: 0.0,
      b: 0.0,
      r: 100.0,
      t: 50.0,
    };
    assert_eq!(
      graphicx_crop_rect(200, 100, &viewport, 1.0),
      Some((0, 50, 100, 50))
    );
    let nothing = GraphicxOp::Trim { l: 0.0, b: 0.0, r: 0.0, t: 0.0 };
    assert_eq!(graphicx_crop_rect(200, 100, &nothing, 1.0), None);
    // A viewport reaching past the image keeps its size, as pdflatex prints it (Perl cuts it to the image).
    let past = GraphicxOp::Clip {
      l: -20.0,
      b: 0.0,
      r: 50.0,
      t: 100.0,
    };
    assert_eq!(
      graphicx_crop_rect(200, 100, &past, 1.0),
      Some((-20, 0, 70, 100))
    );
    // One that shows none of the image crops nothing.
    let apart = GraphicxOp::Clip {
      l: 300.0,
      b: 0.0,
      r: 400.0,
      t: 100.0,
    };
    assert_eq!(graphicx_crop_rect(200, 100, &apart, 1.0), None);
    // 2510.17772 Fig 7: `trim=90 30 50 50` on a 3000×1500 raster at 300 dpi.
    let witness = GraphicxOp::Trim {
      l: 90.0,
      b: 30.0,
      r: 50.0,
      t: 50.0,
    };
    assert_eq!(
      graphicx_crop_rect(3000, 1500, &witness, 300.0 / 72.0),
      Some((375, 208, 2417, 1167))
    );
  }

  /// A PNG's `pHYs` counts per metre, a JFIF density per inch or centimetre,
  /// rounded and truncated to whole dpi as pdfTeX takes them; an aspect-only
  /// density (unit 0) states no resolution.
  #[test]
  fn raster_resolution_reads_png_and_jfif_units() {
    let dir = std::env::temp_dir().join(format!("raster_dpi_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut png = png_header(10, 10)[..33].to_vec();
    png.extend_from_slice(&9u32.to_be_bytes());
    png.extend_from_slice(b"pHYs");
    png.extend_from_slice(&11811u32.to_be_bytes());
    png.extend_from_slice(&11811u32.to_be_bytes());
    png.extend_from_slice(&[1, 0, 0, 0, 0]); // unit, CRC
    let png_path = dir.join("r.png");
    std::fs::write(&png_path, &png).unwrap();
    assert_eq!(
      pdftex_raster_resolution(png_path.to_str().unwrap(), (10.0, 10.0)).ok(),
      Some((300.0, 300.0))
    );
    // Above 65535 dpi pdfTeX ignores the resolution (pdftex.web:34488-34491): 3,000,000 px/m is 76200 dpi.
    png[41..45].copy_from_slice(&3_000_000u32.to_be_bytes());
    std::fs::write(&png_path, &png).unwrap();
    assert_eq!(
      pdftex_raster_resolution(png_path.to_str().unwrap(), (10.0, 10.0)).ok(),
      None
    );
    let jfif = |unit: u8| {
      let mut v = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
      v.extend_from_slice(b"JFIF\0\x01\x02");
      v.push(unit);
      v.extend_from_slice(&[0x00, 0x76, 0x00, 0x76, 0, 0]); // 118 × 118
      v
    };
    let jpg_path = dir.join("r.jpg");
    std::fs::write(&jpg_path, jfif(2)).unwrap();
    assert_eq!(
      pdftex_raster_resolution(jpg_path.to_str().unwrap(), (10.0, 10.0)).ok(),
      Some((299.0, 299.0))
    );
    std::fs::write(&jpg_path, jfif(0)).unwrap();
    assert_eq!(
      pdftex_raster_resolution(jpg_path.to_str().unwrap(), (10.0, 10.0)).ok(),
      None
    );
    std::fs::remove_dir_all(&dir).ok();
  }

  /// A JPEG's density as pdfTeX's `read_jpg_info` reads it (writejpg.c): the segment right after SOI only, a JFIF
  /// `APP0` or an Exif `APP1` (IFD0's rational X/YResolution, an integer quotient, 72 when absent; unit 3 per cm), and
  /// the 65535 cap of pdftex.web:34488 on both. pdflatex (TL 2025) on a 300x150 px JPEG: Exif-only 300 dpi 72.2698pt,
  /// JFIF unit 0 then that Exif 301.12425pt, JFIF 30000 px/cm 301.12425pt ("too large image resolution ignored").
  /// Red (b8358aa0b28): Exif-only None, 30000 px/cm `Some((76200.0, 76200.0))`.
  #[test]
  fn jpeg_resolution_is_the_first_segment_as_pdftex_reads_it() {
    let dir = std::env::temp_dir().join(format!("jpeg_dpi_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("r.jpg");
    let dpi = |bytes: &[u8]| {
      std::fs::write(&path, bytes).unwrap();
      pdftex_raster_resolution(path.to_str().unwrap(), (300.0, 150.0)).ok()
    };
    let jfif = |unit: u8, x: u16, y: u16| {
      let mut v = vec![0xFF, 0xE0, 0x00, 0x10];
      v.extend_from_slice(b"JFIF\0\x01\x02");
      v.push(unit);
      v.extend_from_slice(&x.to_be_bytes());
      v.extend_from_slice(&y.to_be_bytes());
      v.extend_from_slice(&[0, 0]);
      v
    };
    // An Exif APP1: a TIFF header (`II` little-endian or `MM`), IFD0 at 8 with the given (tag, rational) entries and a
    // ResolutionUnit, the rationals after it.
    let exif = |big: bool, res: &[(u16, u32, u32)], unit: Option<u16>| {
      let u16b = |v: u16| {
        if big {
          v.to_be_bytes()
        } else {
          v.to_le_bytes()
        }
      };
      let u32b = |v: u32| {
        if big {
          v.to_be_bytes()
        } else {
          v.to_le_bytes()
        }
      };
      let n = res.len() + usize::from(unit.is_some());
      let mut tiff = if big { b"MM".to_vec() } else { b"II".to_vec() };
      tiff.extend_from_slice(&u16b(42));
      tiff.extend_from_slice(&u32b(8));
      tiff.extend_from_slice(&u16b(n as u16));
      let mut rationals = Vec::new();
      let base = 8 + 2 + 12 * n as u32 + 4;
      for &(tag, num, den) in res {
        tiff.extend_from_slice(&u16b(tag));
        tiff.extend_from_slice(&u16b(5));
        tiff.extend_from_slice(&u32b(1));
        tiff.extend_from_slice(&u32b(base + rationals.len() as u32));
        rationals.extend_from_slice(&u32b(num));
        rationals.extend_from_slice(&u32b(den));
      }
      if let Some(unit) = unit {
        tiff.extend_from_slice(&u16b(296));
        tiff.extend_from_slice(&u16b(3));
        tiff.extend_from_slice(&u32b(1));
        tiff.extend_from_slice(&u16b(unit));
        tiff.extend_from_slice(&[0, 0]);
      }
      tiff.extend_from_slice(&[0; 4]);
      tiff.extend_from_slice(&rationals);
      let mut v = vec![0xFF, 0xE1];
      v.extend_from_slice(&((2 + 6 + tiff.len()) as u16).to_be_bytes());
      v.extend_from_slice(b"Exif\0\0");
      v.extend_from_slice(&tiff);
      v
    };
    let soi = |segments: &[Vec<u8>]| [vec![0xFF, 0xD8], segments.concat()].concat();
    let x300 = exif(false, &[(282, 300, 1), (283, 300, 1)], Some(2));
    assert_eq!(dpi(&soi(std::slice::from_ref(&x300))), Some((300.0, 300.0)));
    assert_eq!(
      dpi(&soi(&[exif(
        true,
        &[(282, 300, 1), (283, 150, 1)],
        Some(2)
      )])),
      Some((300.0, 150.0))
    );
    // An integer quotient, then the centimetre: 2999/10 = 299 px/cm, x 2.54 = 759.46, 759 dpi.
    assert_eq!(
      dpi(&soi(&[exif(
        false,
        &[(282, 2999, 10), (283, 2999, 10)],
        Some(3)
      )])),
      Some((759.0, 759.0))
    );
    // No resolution tags: 72.
    assert_eq!(dpi(&soi(&[exif(false, &[], None)])), Some((72.0, 72.0)));
    // A JFIF segment first decides, even at unit 0; an Exif after it is not read.
    assert_eq!(dpi(&soi(&[jfif(0, 1, 1), x300])), None);
    // Any other first segment (an Adobe APP14) states none, though a JFIF follows.
    let app14 = vec![0xFF, 0xEE, 0x00, 0x04, 0, 0];
    assert_eq!(dpi(&soi(&[app14, jfif(1, 300, 300)])), None);
    // 30000 px/cm = 76200 dpi, above 65535: ignored, as the PNG's.
    assert_eq!(dpi(&soi(&[jfif(2, 30000, 30000)])), None);
    // A zero axis takes the other's value.
    assert_eq!(dpi(&soi(&[jfif(1, 0, 150)])), Some((150.0, 150.0)));
    std::fs::remove_dir_all(&dir).ok();
  }
}
