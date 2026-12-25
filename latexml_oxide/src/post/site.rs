//! A document of a site: the database it shares with the others (Perl `--dbfile`, `--prescan`, `--scan`;
//! LaTeXML.pm:447-476), kept by [`latexml_post::site_db`].

use std::{collections::BTreeSet, path::Path};

use latexml_core::{Info, Warn, common::error::emit_error, util::pathname};
use latexml_post::{
  external_documents::{ExternalDocument, declared},
  extract::Whatsout,
  object_db::ObjectDB,
  site_db::{Origin, OwnRows, SiteDb, Stage},
};
use serde::{Deserialize, Serialize};

/// What the options say of the site.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SitePlan {
  /// `--dbfile`.
  pub dbfile:  String,
  /// The stem of the document's source.
  pub source:  String,
  /// The folder of that source, where it has one of its own (neither standard input nor an archive).
  pub folder:  Option<String>,
  /// `--prescan`: scan the document into the database, and write nothing else.
  pub prescan: bool,
  /// `--scan`, on by default; `--noscan` renders the document from the scan the database holds.
  pub scan:    bool,
}

/// How often a document is placed anew when another took the site's root while it was scanned.
const ROOT_TRIES: usize = 3;

pub(super) struct Site {
  db:       SiteDb,
  file:     String,
  prescan:  bool,
  /// Without a destination a document has no name in the site: it reads the others, and is stored for none.
  stored:   bool,
  /// The view of a document rendered from its earlier scan.
  scanned:  Option<ObjectDB>,
  /// What this run's document declares (`\externaldocument`).
  declared: Vec<ExternalDocument>,
}

/// `path` as the site compares it: absolute (latexmlpost's way, where latexmlc keys a relative destination under an
/// absolute site directory by another name), and canonical.
pub(super) fn absolute(path: &str) -> String {
  let absolute = std::path::absolute(pathname::canonical(path));
  pathname::canonical(
    &absolute.map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned()),
  )
}

/// The destination and the site's directory, by default the destination's, else the database's (Config.pm L466-469).
/// A destination inside the directory only once links are followed is named as [`through_links`] names it.
pub(super) fn places(
  plan: &SitePlan,
  destination: Option<&str>,
  directory: Option<&str>,
) -> (Option<String>, String) {
  let destination = destination.map(absolute);
  let directory = match directory {
    Some(directory) => absolute(directory),
    None => pathname::directory(destination.as_deref().unwrap_or(&absolute(&plan.dbfile))),
  };
  match destination
    .as_deref()
    .and_then(|dest| through_links(dest, &directory))
  {
    Some((dest, directory)) => (Some(dest), directory),
    None => (destination, directory),
  }
}

/// `destination` and the site's `directory` by one spelling, where only their links tell that the one lies in the other;
/// `None` when it does as written. A browser reads a page's `../` as text, so the folders between the site and the page
/// keep their names, links or not; where no folder above the page is the site, the page is named by where it leads.
pub(super) fn through_links(destination: &str, directory: &str) -> Option<(String, String)> {
  let folder = pathname::directory(destination);
  let folder = if folder.is_empty() { "." } else { &folder };
  if pathname::is_contained(folder, directory).is_some() {
    return None;
  }
  let directory = pathname::resolved(directory);
  let written = pathname::absolute(destination);
  let written = Path::new(&written);
  let within = written
    .ancestors()
    .skip(1)
    .find(|above| pathname::resolved(&above.to_string_lossy()) == directory)
    .and_then(|site| written.strip_prefix(site).ok())
    .map(|page| pathname::concat(&directory, &page.to_string_lossy()));
  let dest = within.unwrap_or_else(|| pathname::resolved_directory_of(destination));
  pathname::is_contained(&pathname::directory(&dest), &directory).map(|_| (dest, directory))
}

/// The folder of the site that the CSS and scripts of what an archive packs stand in, when that is not the site itself:
/// an EPUB's `OPS`, whose files alone its manifest lists (Perl's `resource_directory`, LaTeXML.pm:213).
pub(crate) fn resource_directory(
  whatsout: Whatsout,
  destination: Option<&str>,
  directory: Option<&str>,
) -> Option<String> {
  if !whatsout.is_archive() {
    return None;
  }
  let folder = pathname::directory(destination?);
  Some(latexml_post::document::pathdiff(&folder, directory?))
    .filter(|folder| !matches!(folder.as_str(), "" | "."))
}

impl Site {
  /// Open the database for the document `doc`, its destination within the site at `directory` (`None`: an archive is
  /// made in a folder of its own). With `--noscan` its earlier scan is loaded here; one the database does not hold is
  /// reported, and made.
  pub(super) fn open(plan: &SitePlan, doc: Option<&str>, directory: Option<&str>) -> Self {
    let file = absolute(&plan.dbfile);
    // (from the database's folder, so that a site can be moved)
    let from_database = |folder: &str| {
      let beside = pathname::directory(&pathname::resolved(&file));
      let folder = pathname::relative(&pathname::resolved(folder), &beside);
      if folder.is_empty() {
        ".".to_string()
      } else {
        folder
      }
    };
    let origin = Origin {
      source:        plan.source.clone(),
      folder:        directory.map(from_database),
      source_folder: plan.folder.as_deref().map(from_database),
    };
    // LaTeXML.pm:448-450. A directory that cannot be made shows at the open.
    if let Some(parent) = Path::new(&file).parent().filter(|_| doc.is_some()) {
      let _ = std::fs::create_dir_all(parent);
    }
    let mut db = SiteDb::open(Path::new(&file), doc.unwrap_or_default(), origin);
    if doc.is_none() {
      Warn!(
        "expected",
        "destination",
        format!(
          "Without --destination this document has no place in the site: it reads the database {file}, and is not \
           stored there"
        )
      );
    }
    let mut scanned = None;
    if !plan.scan && doc.is_some() {
      let view = db.load(OwnRows::Kept);
      if db.has_document() {
        scanned = Some(view);
      } else {
        Warn!(
          "expected",
          "scan",
          format!(
            "The site database {file} has no scan of {}; --noscan is ignored and the document is scanned",
            doc.unwrap_or_default()
          )
        );
      }
    }
    Site {
      db,
      file,
      prescan: plan.prescan,
      stored: doc.is_some(),
      scanned,
      declared: Vec::new(),
    }
  }

  /// Whether the document's earlier scan serves, so that none is made.
  pub(super) fn is_scanned(&self) -> bool { self.scanned.is_some() }

  /// The site as the document sees it, once `own` holds its scan (made apart from the others, so that it is the same
  /// whatever they stored; with `--noscan`, the ids of its pages only): stored, unless the run stores nothing. `pages`
  /// are the document's, within the site.
  pub(super) fn view(&mut self, own: ObjectDB, pages: BTreeSet<String>) -> ObjectDB {
    self.declared = declared(&own);
    if let Some(view) = self.scanned.take() {
      let scanned = view.own_pages();
      if self.db.check_scan(&view, &own) && !scanned.is_empty() && scanned != pages {
        Warn!(
          "unexpected",
          "scan",
          format!(
            "The scan in the site database {} is of a document split into other pages, so links may lead nowhere; \
             scan it again with the options it is rendered with",
            self.file
          )
        );
      }
      return view;
    }
    for _ in 0..ROOT_TRIES {
      let mut db = self.db.load_with(&own);
      self.db.hang(&mut db);
      if !self.stored {
        return db;
      }
      match self.db.store(&db, Stage::Scan) {
        // Another document became the site's root since the load: this one hangs under it.
        Some(stored) if stored.root_taken => {},
        Some(stored) => {
          Info!(
            "scan",
            "dbfile",
            format!(
              "Stored {} entries in the site database {}",
              stored.entries, self.file
            )
          );
          return db;
        },
        // (reported)
        None => {
          if self.prescan {
            emit_error(
              "I/O",
              "dbfile",
              &format!("The prescan could not be stored in {}", self.file),
            );
          }
          return db;
        },
      }
    }
    emit_error(
      "unexpected",
      "SITE_ROOT",
      &format!(
        "In the site database {} another document became the site's root each of the {ROOT_TRIES} times this one was \
         placed; it is not stored, until it is scanned again",
        self.file
      ),
    );
    self.db.load_with(&own)
  }

  /// Once the index and the bibliography are made, the last to write into `db`: their entries stored, and the labels
  /// the site leaves open reported, once for the run.
  pub(super) fn finish(&mut self, mut db: ObjectDB) -> ObjectDB {
    if self.db.shares_ids(&db) || self.db.declares_itself() {
      db = self.db.load_with(&db);
    }
    if self.stored {
      self.db.store(&db, Stage::Render);
    }
    // (xr's Warning, xr.sty:82, which the core leaves to post in a site)
    for aux in self.db.unanswered(&self.declared) {
      Warn!(
        "missing_file",
        aux,
        format!("No file {aux}; labels not imported (xr)")
      );
    }
    let ambiguous = self.db.ambiguous(&db);
    if !ambiguous.is_empty() {
      let named: Vec<String> = ambiguous
        .iter()
        .map(|(label, documents)| format!("{label} ({})", documents.join(", ")))
        .collect();
      Warn!(
        "unexpected",
        "label",
        format!(
          "Not defined here, but in several other documents of the site, so the link goes to the last of them: {}",
          named.join("; ")
        )
      );
    }
    latexml_post::crossref::settle_copies(&db);
    db
  }
}
